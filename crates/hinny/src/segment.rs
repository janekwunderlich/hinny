//! One immutable, memory-mapped segment of the text index: posting lists per (field, term), a term
//! dictionary, and per passage its field lengths, key, version and passage number.
//!
//! Posting lists are cut into blocks of 128 passages. A full block is bit-packed (`bitpack`):
//! document gaps, then term frequencies. The last, partial block uses variable-byte numbers, as in
//! Lucene and Tantivy (most terms occur in a few passages). A list of 128 passages or more starts
//! with a 16-byte header per block (its last document, where its data and impacts are, the bit
//! widths, its size), so skipping reads 16 bytes per 128 documents and never touches the data it
//! skips.
//!
//! Each block also has its *impacts*: the (term frequency, field length) pairs no other pair in the
//! block beats on both (a Pareto front, at most 8; Lucene's impacts). BM25 grows with frequency and
//! shrinks with length, so the best score in a block is at one of them, under any collection
//! statistics. Stored this way, block bounds stay exact when idf and average lengths are global
//! across segments and change as segments come and go; a score precomputed at build time would
//! not. Shorter lists have no headers: the dictionary holds their last document and impacts.
//!
//! The dictionary is front-coded in blocks of 32 terms (each term as the bytes it shares with the
//! one before plus the rest, numbers as variable-byte), with every block's offset in an index that
//! lookups binary-search by the blocks' first terms.
//!
//! Layout (little-endian): a 256-byte header; posting lists (written as a stream, so building and
//! merging never hold them all); the dictionary index and dictionary; then per passage: keys,
//! versions, passage numbers, the passages ordered by key, exact field lengths (u16), and length
//! codes (a byte, what scoring reads); then the attribute columns (`attrs`) and the vectors
//! (`vector`: clusters, 1-bit codes, full-precision rows), each array 16-byte aligned.
//!
//! The vectors are stored as a search reads them: the codes in FastScan's blocks of 32, what an
//! estimate needs of each vector beside its code, and the full-precision rows in the codes' order,
//! so a cluster's rows are together. A search maps them and builds nothing; before version 8 the
//! first search of a segment read every code to lay them out in memory of its own, and a rerank
//! read rows scattered over the file.
//!
//! The file ends with a CRC-32 of every mebibyte after the header (`verify` checks them), and the
//! header carries its own, checked when the segment is opened.

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::Path;

use memmap2::Mmap;
use rayon::prelude::*;

use crate::attrs::{Bound, Column, Kind, NO_INT, Row, Value};
use crate::bitmap::Bitmap;
use crate::bitpack::{self, BLOCK};
use crate::blob::{self, Blob, TextRef};
use crate::mips_bounds::{self, SummariesRef};
use crate::router::Router;
use crate::vector;
use crate::norms;
use crate::analysis::Analyzer;

const MAGIC: u32 = u32::from_le_bytes(*b"HNYS");
/// 11: vectors coded in a width that isn't a power of two (`rotation`), of one field or several;
/// otherwise as version 10. Only such a segment is written as 11, so one whose dimensions pad to
/// a power of two either way (256, 512, 1,024) is 8, 9 or 10 to the byte, and a build from before
/// refuses the others by number. Vectors built into a generation of an earlier version are
/// coded as wide as it is, and their segment is of the version it would have been then.
/// 10: vectors of more than one field (a namespace's named vectors): the first field's where
/// they always were, every other field's in a section of its own that an extension directory
/// (`EXTS`, its offset at header byte 192) names under the tag `VECS`. Every vector section of
/// a version 10 segment names its metric, as version 9's does. Only a segment that holds
/// vectors of a field past the first is written as 10, so one of a single field is 8 or 9 to
/// the byte, and a build from before reads it as it always did and refuses the others by
/// number.
/// 9: vectors compared by another metric than cosine (`vector::Metric`), which the vector header
/// then names; for dot product with what its search keeps per vector and per list (`along`,
/// `longest`), and where a flag says so what each list and block can hold at most
/// (`HAS_SPANS`). Only such a segment is written as 9: one whose vectors are cosine's, or that
/// has none, is version 8 to the byte, and a build from before metrics reads it as it always
/// did and refuses the others by number.
/// 8: the vectors as a search reads them (blocked codes, estimate factors, rows in code order),
/// in lists by the centroids of a generation that segments share (`vector::Generation`), and
/// checksums (of the header, and of every mebibyte after it).
/// 7: full-precision vectors in half precision (a flag in the vector header, 0 before).
/// 6: 64-bit string offsets, and stored text in blob files (references in a section of its own).
/// 5: vectors. 4: without them (its vector slot in the header is always 0).
/// How many conditions' matches a segment keeps (`Segment::matching_kept`): a bit a document
/// each, so at most 4 bytes a document.
pub const KEPT_FILTERS: usize = 32;
/// The newest version this build reads, and the one it writes for vectors whose width isn't a
/// power of two; else vectors of more than one field are `FIELDS_VERSION`, a single field's of
/// another metric than cosine `METRIC_VERSION`, and every other segment is `COSINE_VERSION`.
const VERSION: u32 = 11;
const FIELDS_VERSION: u32 = 10;
const METRIC_VERSION: u32 = 9;
const COSINE_VERSION: u32 = 8;
/// A version 10 segment's extension directory: these 4 bytes, how many entries (u32), then per
/// entry its tag (4 bytes), flags (u32: bit 0, a reader that doesn't know the tag must refuse
/// the segment), and where its bytes are and how many (u64 each). A reader skips an optional
/// extension it doesn't know.
const EXTS_MAGIC: &[u8; 4] = b"EXTS";
const EXT_ENTRY: usize = 24;
const EXT_REQUIRED: u32 = 1;
/// The extension of the vector fields past the first: how many (u32), then per field its
/// number (u32), 4 bytes of zeros, and where its vector section starts (u64).
const VECS: &[u8; 4] = b"VECS";
/// The bytes before a version 8 segment's centroids: what earlier versions had (32), the
/// generation, what it was trained on and measured on (16), and a probe budget per depth.
const VECTOR_HEADER: usize = 48 + 4 * vector::DEPTHS;
/// What version 9 adds to them: the metric (u32), flags (u32, `HAS_SPANS`), and 8 bytes of zeros
/// that keep the arrays after it where they are aligned.
const METRIC_HEADER: usize = 16;
/// After the rows of a section of dot product's are what its lists and blocks can hold at most
/// (`vector::Span`: one a list, one a block). A build from before there were any wrote 0 here and
/// reads no flags and nothing after the rows, so it reads a segment with them as it did, and this
/// one reads a segment without them and only skips less.
const HAS_SPANS: u32 = 1;
/// And after those, the directions its lists' rests lie along (`mips_bounds::Summaries`: where each
/// list's axes start, the axes, their bytes, then per list a radius and its centroid's squared
/// length), read and passed by in the same way.
const HAS_SUMMARIES: u32 = 2;
/// The bytes one checksum covers.
const SUM_CHUNK: usize = 1 << 20;
const SUMS_MAGIC: u32 = 0x534d_5553; // "SUMS"
pub const MAX_FIELDS: usize = 8;
const HEADER: usize = 256;
pub const BLOCK_HEADER: usize = 16;
const DICT_BLOCK: usize = 32;
pub const MAX_IMPACTS: usize = 8;

// MARK: Impacts

/// The (term frequency, length code) pairs a block's best score can come from.
#[derive(Clone, Copy, Debug, Default)]
pub struct Impacts {
    pub n: u8,
    pub pairs: [(u32, u8); MAX_IMPACTS],
}

impl Impacts {
    /// The Pareto front of `pairs` (higher frequency and shorter field both win). Past
    /// `MAX_IMPACTS`, neighbours are merged into one pair with the higher frequency and the
    /// shorter length of the two, which still bounds both.
    pub fn front(pairs: &mut [(u32, u8)]) -> Impacts {
        // Shortest first; for one length, the highest frequency.
        pairs.sort_unstable_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)));
        let mut front: Vec<(u32, u8)> = Vec::new();
        for &(tf, norm) in pairs.iter() {
            // Longer than everything kept so far: only worth keeping with a higher frequency.
            if front.last().is_none_or(|&(best, _)| tf > best) {
                front.push((tf, norm));
            }
        }
        while front.len() > MAX_IMPACTS {
            // Merge the closest neighbours in frequency.
            let i = (0..front.len() - 1).min_by_key(|&i| front[i + 1].0 - front[i].0).unwrap();
            front[i] = (front[i + 1].0, front[i].1);
            front.remove(i + 1);
        }
        let mut out = Impacts { n: front.len() as u8, ..Default::default() };
        out.pairs[..front.len()].copy_from_slice(&front);
        out
    }

    /// The best term-frequency factor, tf / (tf + k1 (1 − b + b len / avg)), for these statistics.
    #[inline]
    pub fn bound(&self, cache: &[f32; 256]) -> f32 {
        let mut best = 0f32;
        for &(tf, norm) in &self.pairs[..self.n as usize] {
            let tf = tf as f32;
            best = best.max(tf / (tf + cache[norm as usize]));
        }
        best
    }

    /// The highest term frequency (for a sparse field: the highest weight, in hundredths).
    pub fn max_tf(&self) -> f32 {
        self.pairs[..self.n as usize].iter().map(|&(tf, _)| tf).max().unwrap_or(0) as f32
    }

    fn write(&self, out: &mut Vec<u8>) {
        for &(tf, norm) in &self.pairs[..self.n as usize] {
            put_varint(out, tf as u64);
            out.push(norm);
        }
    }

    fn read(b: &[u8], at: &mut usize, n: u8) -> Impacts {
        let mut out = Impacts { n, ..Default::default() };
        for p in &mut out.pairs[..n as usize] {
            let tf = varint(b, at) as u32;
            *p = (tf, b[*at]);
            *at += 1;
        }
        out
    }

    /// Both together (for a whole list from its blocks).
    pub fn union(&self, other: &Impacts) -> Impacts {
        let mut pairs: Vec<(u32, u8)> = self.pairs[..self.n as usize].iter().chain(&other.pairs[..other.n as usize]).copied().collect();
        Impacts::front(&mut pairs)
    }
}

/// What the dictionary knows about one (field, term).
#[derive(Clone, Copy, Debug)]
pub struct TermInfo {
    pub field: u8,
    pub df: u32,
    /// File offset of the list: its block headers if it has them, else its data.
    pub postings: u64,
    /// The list's last document.
    pub last: u32,
    /// Over the whole list (an upper bound for every block).
    pub impacts: Impacts,
}

impl TermInfo {
    pub fn blocks(&self) -> u32 {
        self.df.div_ceil(BLOCK as u32)
    }

    /// Lists of a full block or more have block headers.
    pub fn has_headers(&self) -> bool {
        self.df as usize >= BLOCK
    }
}

/// One posting list in the file, block by block.
#[derive(Clone, Copy)]
pub(crate) struct ListView<'a> {
    pub bytes: &'a [u8],
    pub info: TermInfo,
    start: usize,
    headers: bool,
}

impl<'a> ListView<'a> {
    pub fn new(bytes: &'a [u8], info: TermInfo) -> ListView<'a> {
        ListView { bytes, info, start: info.postings as usize, headers: info.has_headers() }
    }

    #[inline]
    pub fn blocks(&self) -> usize {
        self.info.blocks() as usize
    }

    #[inline]
    pub fn last(&self, b: usize) -> u32 {
        if self.headers { u32_at(self.bytes, self.start + b * BLOCK_HEADER) } else { self.info.last }
    }

    /// Where block `b`'s data is, its size, and its bit widths (0, 0 for variable-byte).
    #[inline]
    pub fn block(&self, b: usize) -> (usize, usize, u8, u8) {
        if self.headers {
            let h = self.start + b * BLOCK_HEADER;
            (self.start + u32_at(self.bytes, h + 4) as usize, self.bytes[h + 10] as usize + 1, self.bytes[h + 8], self.bytes[h + 9])
        } else {
            (self.start, self.info.df as usize, 0, 0)
        }
    }

    #[inline]
    pub fn impacts(&self, b: usize) -> Impacts {
        if self.headers {
            let h = self.start + b * BLOCK_HEADER;
            let mut at = self.start + u32_at(self.bytes, h + 12) as usize;
            Impacts::read(self.bytes, &mut at, self.bytes[h + 11])
        } else {
            self.info.impacts
        }
    }

    /// Decodes block `b`: documents (absolute) and term frequencies; returns how many.
    pub fn decode(&self, b: usize, docs: &mut [u32; BLOCK], tfs: &mut [u32; BLOCK], with_tfs: bool) -> usize {
        let (at, n, gw, fw) = self.block(b);
        if n == BLOCK {
            bitpack::unpack(&self.bytes[at..], gw, docs);
            if with_tfs {
                bitpack::unpack(&self.bytes[at + 16 * gw as usize..], fw, tfs);
            }
        } else {
            let mut p = at;
            for d in &mut docs[..n] {
                *d = varint(self.bytes, &mut p) as u32;
            }
            for f in &mut tfs[..n] {
                *f = varint(self.bytes, &mut p) as u32;
            }
        }
        let mut prev = if b == 0 { -1i64 } else { self.last(b - 1) as i64 };
        for d in &mut docs[..n] {
            prev += *d as i64 + 1;
            *d = prev as u32;
        }
        n
    }

    /// Frequencies of a bit-packed block (decoded later than its documents).
    pub fn decode_tfs(&self, b: usize, tfs: &mut [u32; BLOCK]) {
        let (at, _, gw, fw) = self.block(b);
        bitpack::unpack(&self.bytes[at + 16 * gw as usize..], fw, tfs);
    }
}

// MARK: Reading

pub struct Segment {
    map: Mmap,
    pub docs: u32,
    pub fields: usize,
    pub total_tokens: [u64; MAX_FIELDS],
    terms: usize,
    dict_blocks: usize,
    dict_index: usize,
    norms: usize,
    lengths: usize,
    keys: usize,
    versions: usize,
    passages: usize,
    key_order: usize,
    /// Attribute columns: name, kind, where the data starts.
    attrs: Vec<(String, Kind, usize)>,
    /// Each column's codes and dictionary (version 8 on; none: integers and offsets as before).
    layouts: Vec<Option<crate::attrs::Layout>>,
    /// Each vector field's section, if any of its documents have vectors of that field: the
    /// first field's from the header (byte 168), the others' from the `VECS` extension.
    vectors: Vec<Option<VectorSection>>,
    /// Each field's rotation, made on first use.
    rotation: Vec<std::sync::OnceLock<vector::Rotation>>,
    /// And the groups its centroids are in, if there are so many (`router`).
    router: Vec<std::sync::OnceLock<Router>>,
    /// Per vector, what estimates need (`vector::Pre`), made when the segment is first searched
    /// (before version 8, which had one vector field: the first's).
    pre: std::sync::OnceLock<Vec<vector::Pre>>,
    /// Its codes in FastScan's order (`vector::Blocked`), made when the segment is first searched
    /// (before version 8, as `pre`).
    blocked: std::sync::OnceLock<vector::Blocked>,
    /// Some key has more than one passage, found on first use.
    repeats: std::sync::OnceLock<bool>,
    /// The documents the conditions asked about most recently match (`matching_kept`).
    kept: std::sync::Mutex<Vec<(Bound, std::sync::Arc<Bitmap>)>>,
    /// String offsets are 64-bit (version 6 on) instead of 32.
    wide: bool,
    /// Stored text: the blob files this segment points into, and where its references start.
    blobs: Vec<(u64, std::sync::Arc<Blob>)>,
    refs: usize,
    /// Where the checksums start and how many there are (version 8 on).
    sums: Option<(usize, usize)>,
}

/// Where each array of the vector section starts in the file.
#[derive(Clone, Copy, Debug)]
struct VectorSection {
    dims: usize,
    padded: usize,
    clusters: usize,
    count: usize,
    seed: u64,
    nprobe: usize,
    centroids: usize,
    radius: usize,
    offsets: usize,
    docs: usize,
    /// Before version 8: the codes one after another, and each vector's two factors; a search
    /// lays them out in memory.
    codes: usize,
    norms: usize,
    ips: usize,
    /// Since version 8: the codes in blocks (`vector::Blocked`: each cluster's first block, the
    /// blocks, how many) and `vector::Pre` per vector, as a search reads them.
    starts: usize,
    blocks: usize,
    block_count: usize,
    pre: usize,
    /// Rows are in the codes' order (version 8 on).
    by_code: bool,
    /// The generation its lists are of (version 8 on; 0: one cluster, or clusters of its own
    /// from before), and how many vectors that was trained on.
    generation: u64,
    trained_on: u32,
    /// Probe budgets by depth, measured when the generation was trained (`vector::Budgets`).
    budgets: vector::Budgets,
    /// How the vectors are compared (version 9 on; before, and in a version 8 segment, cosine),
    /// and for dot product (0 otherwise) where `vector::Built`'s `along` (per vector, in the
    /// codes' order) and `longest` (per list) are.
    metric: vector::Metric,
    along: usize,
    longest: usize,
    /// Where `vector::Built`'s spans are (0: a segment without them).
    list_spans: usize,
    block_spans: usize,
    /// Where `vector::Built`'s summaries are, if it has them.
    summaries: Option<SummariesAt>,
    rows: usize,
    full: usize,
    /// Full-precision rows as f16 (else f32).
    half: bool,
}

/// Where the arrays of a vector section's summaries are (`mips_bounds::Summaries`).
#[derive(Clone, Copy, Debug)]
struct SummariesAt {
    starts: usize,
    /// How many axes there are, over all lists.
    count: usize,
    axes: usize,
    directions: usize,
    radius: usize,
    centroid_sq: usize,
}

/// A bit per little-endian i64 of `col`: whether it's in [lo, hi]. One comparison per value, a
/// word of bits at a time (on x86-64 compiled for AVX2 where the processor has it: SSE2, all a
/// plain build may use, has no 64-bit comparison to vectorize this with).
fn in_range(col: &[u8], lo: i64, hi: i64) -> Vec<u64> {
    #[cfg(target_arch = "x86_64")]
    {
        #[target_feature(enable = "avx2")]
        unsafe fn wide(col: &[u8], lo: i64, hi: i64) -> Vec<u64> {
            in_range_portable(col, lo, hi)
        }
        if std::arch::is_x86_feature_detected!("avx2") {
            // SAFETY: the processor has AVX2.
            return unsafe { wide(col, lo, hi) };
        }
    }
    in_range_portable(col, lo, hi)
}

#[inline(always)]
fn in_range_portable(col: &[u8], lo: i64, hi: i64) -> Vec<u64> {
    // Unsigned after subtracting lo: one comparison for both ends (NO_INT is below any lo).
    let width = hi.wrapping_sub(lo) as u64;
    col.chunks(512)
        .map(|word| {
            let mut bits = 0u64;
            for (i, x) in word.chunks_exact(8).enumerate() {
                let v = i64::from_le_bytes(x.try_into().unwrap());
                bits |= ((v.wrapping_sub(lo) as u64 <= width && lo <= hi) as u64) << i;
            }
            bits
        })
        .collect()
}

/// Which strings of a column a condition accepts.
enum Wanted<'a> {
    /// Any: the document has one.
    Any,
    /// One of these, exactly.
    Exactly(&'a [&'a str]),
    /// Those that start with this, without case (the condition already lowercased).
    Starting(&'a str),
    /// Those this is in, without case (the condition already lowercased).
    Containing(&'a str),
    /// Those the whole of which matches this pattern (`attrs::glob`); with `true`, without case
    /// (the pattern already lowercased).
    Matching(&'a str, bool),
}

/// A file offset or length as a `usize`, if it is one.
fn offset(v: u64) -> Option<usize> {
    usize::try_from(v).ok()
}

// Every array of a vector section starts 16-byte aligned: the section does, its header is a
// multiple of 16 long, and the writer pads each array to 16.
const _: () = assert!(VECTOR_HEADER.is_multiple_of(16) && METRIC_HEADER.is_multiple_of(16) && std::mem::align_of::<vector::Pre>() <= 16);

/// A vector section that starts at `vat` of a segment of `version` holding `docs` passages:
/// where each of its arrays is. Every array is checked to start 16-byte aligned (enough for
/// any type `Segment::slice` reads it as) and to end at or before `body_end` (the checksums,
/// in a segment with them; the end of the file before), so that reading it never leaves the
/// map.
fn vector_section(map: &[u8], vat: usize, version: u32, docs: usize, body_end: usize, path: &Path) -> std::io::Result<VectorSection> {
    use std::io::{Error, ErrorKind};
    let damaged = |what: &str| Error::new(ErrorKind::InvalidData, format!("segment {} is damaged: a vector section {what}", path.display()));
    debug_assert!(body_end <= map.len());
    let body = &map[..body_end];
    if vat < HEADER || !vat.is_multiple_of(16) {
        return Err(damaged("is not aligned"));
    }
    let summed = version >= 8;
    // Version 8's header is 80 bytes longer: the generation, what it was trained on,
    // how many vectors its probe budgets were measured on, and the budgets.
    // Version 9's is longer again, by the metric; without one the vectors are cosine's. (So is
    // every section of version 10.)
    let with_metric = version >= 9;
    let head = if with_metric { VECTOR_HEADER + METRIC_HEADER } else if summed { VECTOR_HEADER } else { 32 };
    if vat.checked_add(head).is_none_or(|end| end > body_end) {
        return Err(damaged("is cut short"));
    }
    let (dims, padded, clusters, count) = (u32_at(body, vat) as usize, u32_at(body, vat + 4) as usize, u32_at(body, vat + 8) as usize, u32_at(body, vat + 12) as usize);
    let seed = u64_at(body, vat + 16);
    let nprobe = u32_at(body, vat + 24) as usize;
    let half = u32_at(body, vat + 28) == 1;
    if !crate::rotation::fits(dims, padded) || (version < 11 && !padded.is_power_of_two()) || clusters == 0 || count == 0 || count > docs || u32_at(body, vat + 28) > 1 {
        return Err(damaged("has dimensions it can't have"));
    }
    let mut budgets = vector::Budgets::default();
    let mut metric = vector::Metric::Cosine;
    let mut flags = 0;
    let (mut generation, mut trained_on) = (0, 0);
    if summed {
        (generation, trained_on) = (u64_at(body, vat + 32), u32_at(body, vat + 40));
        budgets.measured_on = u32_at(body, vat + 44);
        for (i, b) in budgets.by_depth.iter_mut().enumerate() {
            *b = u32_at(body, vat + 48 + i * 4);
        }
        if with_metric {
            metric = vector::Metric::from_code(u32_at(body, vat + VECTOR_HEADER)).ok_or_else(|| Error::new(ErrorKind::InvalidData, format!("segment {} is damaged: its vectors are of a metric this hinny doesn't know", path.display())))?;
            flags = u32_at(body, vat + VECTOR_HEADER + 4);
        }
    }
    let mut at = vat + head;
    // An array of `bytes` (none: more than a file can hold): where it starts, once it is known
    // to be aligned and to end inside the body.
    let mut take = |bytes: Option<usize>| -> std::io::Result<usize> {
        let bytes = bytes.ok_or_else(|| damaged("is larger than a file can be"))?;
        let start = at;
        if !start.is_multiple_of(16) {
            return Err(damaged("is not aligned"));
        }
        let end = start.checked_add(bytes).filter(|&end| end <= body_end).ok_or_else(|| damaged("is cut short"))?;
        at = end.checked_next_multiple_of(16).filter(|&aligned| aligned <= body_end).ok_or_else(|| damaged("is cut short"))?;
        Ok(start)
    };
    let mul = |a: usize, b: usize| a.checked_mul(b);
    let lists = clusters.checked_add(1);
    let centroids = take(mul(clusters, padded).and_then(|n| mul(n, 4)))?;
    let radius = take(mul(clusters, 4))?;
    let offsets = take(lists.and_then(|n| mul(n, 4)))?;
    let docs_at = take(mul(count, 4))?;
    let (mut codes, mut norms_at, mut ips, mut starts, mut blocks, mut block_count, mut pre) = (0, 0, 0, 0, 0, 0, 0);
    if summed {
        starts = take(lists.and_then(|n| mul(n, 4)))?;
        // How many blocks there are is the last of their starts (inside the body: `take`).
        block_count = u32_at(body, starts + clusters * 4) as usize;
        blocks = take(mul(padded, 4).and_then(|block| mul(block_count, block)))?;
        pre = take(mul(count, std::mem::size_of::<vector::Pre>()))?;
    } else {
        // `padded` is a multiple of 64: the codes are whole u64s.
        codes = take(mul(count, padded / 64).and_then(|n| mul(n, 8)))?;
        norms_at = take(mul(count, 4))?;
        ips = take(mul(count, 4))?;
    }
    let (along, longest) = if metric == vector::Metric::Dot { (take(mul(count, 4))?, take(mul(clusters, 4))?) } else { (0, 0) };
    let rows = take(mul(docs, 4))?;
    let full = take(mul(count, dims).and_then(|n| mul(n, if half { 2 } else { 4 })))?;
    let spans = |n: usize| mul(n, std::mem::size_of::<vector::Span>());
    let (list_spans, block_spans) = if metric == vector::Metric::Dot && flags & HAS_SPANS != 0 { (take(spans(clusters))?, take(spans(block_count))?) } else { (0, 0) };
    let summaries = if metric == vector::Metric::Dot && flags & HAS_SPANS != 0 && flags & HAS_SUMMARIES != 0 {
        let starts = take(lists.and_then(|n| mul(n, 4)))?;
        let axes_before = |c: usize| u32_at(body, starts + c * 4);
        if axes_before(0) != 0 || (0..clusters).any(|c| axes_before(c + 1).checked_sub(axes_before(c)).is_none_or(|n| n as usize > mips_bounds::MAX_AXES)) {
            return Err(damaged("has invalid axes"));
        }
        let count = axes_before(clusters) as usize;
        Some(SummariesAt { starts, count, axes: take(mul(count, std::mem::size_of::<mips_bounds::Axis>()))?, directions: take(mul(count, padded))?, radius: take(mul(clusters, 4))?, centroid_sq: take(mul(clusters, 4))? })
    } else {
        None
    };
    if u32_at(body, offsets) != 0 || u32_at(body, offsets + clusters * 4) as usize != count || (summed && u32_at(body, starts) != 0) {
        return Err(damaged("has invalid list boundaries"));
    }
    for c in 0..clusters {
        let first = u32_at(body, offsets + c * 4);
        let last = u32_at(body, offsets + (c + 1) * 4);
        if last < first || (summed && u32_at(body, starts + (c + 1) * 4).checked_sub(u32_at(body, starts + c * 4)) != Some((last - first).div_ceil(32))) {
            return Err(damaged("has invalid list boundaries"));
        }
    }
    for j in 0..count {
        let doc = u32_at(body, docs_at + j * 4) as usize;
        if doc >= docs { return Err(damaged("has an invalid document number")); }
        let row = u32_at(body, rows + doc * 4) as usize;
        if row >= count || (summed && row != j) { return Err(damaged("has an invalid vector row")); }
    }
    for d in 0..docs {
        let row = u32_at(body, rows + d * 4);
        if row != u32::MAX && row as usize >= count { return Err(damaged("has an invalid vector row")); }
    }
    Ok(VectorSection { dims, padded, clusters, count, seed, nprobe, centroids, radius, offsets, docs: docs_at, codes, norms: norms_at, ips, starts, blocks, block_count, pre, by_code: summed, generation, trained_on, budgets, metric, along, longest, list_spans, block_spans, summaries, rows, full, half })
}

impl Segment {
    pub fn open(path: &Path) -> std::io::Result<Segment> {
        let file = File::open(path)?;
        let bad = || std::io::Error::new(std::io::ErrorKind::InvalidData, "not a text segment");
        if file.metadata()?.len() < HEADER as u64 { return Err(bad()); }
        let map = unsafe { Mmap::map(&file)? };
        if map.len() < HEADER || u32_at(&map, 0) != MAGIC || u32_at(&map, 4) < 8 {
            return Err(bad());
        }
        if u32_at(&map, 4) > VERSION {
            return Err(crate::index::too_new(&format!("segment {}", path.display()), u32_at(&map, 4), VERSION));
        }
        let damaged = |what: &str| std::io::Error::new(std::io::ErrorKind::InvalidData, format!("segment {} is damaged: {what}", path.display()));
        let version = u32_at(&map, 4);
        let summed = version >= 8;
        if summed && crc32fast::hash(&map[..HEADER - 4]) != u32_at(&map, HEADER - 4) {
            return Err(damaged("its header doesn't match its checksum"));
        }
        // The checksums: where they start (after everything they cover), how many, and their own.
        // Everything the header points to is before them, in what they cover: the body.
        let mut sums = None;
        let mut body_end = map.len();
        if summed {
            let short = || damaged("its checksums are cut short");
            let at = offset(u64_at(&map, 184)).ok_or_else(short)?;
            if !at.is_multiple_of(8) || at < HEADER || at.checked_add(16).is_none_or(|end| end > map.len()) || u32_at(&map, at) != SUMS_MAGIC {
                return Err(short());
            }
            let count = u32_at(&map, at + 8) as usize;
            let end = count.checked_mul(4).and_then(|n| n.checked_add(at + 12)).filter(|end| end.checked_add(4).is_some_and(|e| e <= map.len())).ok_or_else(short)?;
            if u32_at(&map, at + 4) as usize != SUM_CHUNK || count != (at - HEADER).div_ceil(SUM_CHUNK) {
                return Err(short());
            }
            if crc32fast::hash(&map[at..end]) != u32_at(&map, end) {
                return Err(damaged("its checksums don't match their own"));
            }
            sums = Some((at, count));
            body_end = at;
        }
        // Whether `len` bytes at `at` are in the body.
        let within = |at: usize, len: usize| at >= HEADER && at.checked_add(len).is_some_and(|end| end <= body_end);
        let docs = u32_at(&map, 8);
        let fields = u32_at(&map, 12) as usize;
        let mut slots = [0usize; 8];
        for (i, slot) in slots.iter_mut().enumerate() {
            *slot = offset(u64_at(&map, 96 + i * 8)).ok_or_else(bad)?;
        }
        let s = Segment {
            docs,
            fields,
            terms: u32_at(&map, 16) as usize,
            dict_blocks: u32_at(&map, 20) as usize,
            total_tokens: std::array::from_fn(|f| u64_at(&map, 24 + f * 8)),
            dict_index: slots[0],
            norms: slots[2],
            lengths: slots[3],
            keys: slots[4],
            versions: slots[5],
            passages: slots[6],
            key_order: slots[7],
            attrs: Vec::new(),
            layouts: Vec::new(),
            vectors: Vec::new(),
            rotation: Vec::new(),
            router: Vec::new(),
            pre: std::sync::OnceLock::new(),
            blocked: std::sync::OnceLock::new(),
            repeats: std::sync::OnceLock::new(),
            kept: std::sync::Mutex::new(Vec::new()),
            wide: version >= 6,
            blobs: Vec::new(),
            refs: 0,
            sums,
            map,
        };
        let docs_n = docs as usize;
        let sized = |at: usize, n: usize, each: usize| n.checked_mul(each).is_some_and(|len| within(at, len));
        if fields > MAX_FIELDS || !within(slots[1], 0) || !fields.checked_mul(docs_n).is_some_and(|n| sized(s.lengths, n, 2)) || !sized(s.keys, docs_n, 8) || !sized(s.versions, docs_n, 8) || !sized(s.passages, docs_n, 4) || !sized(s.norms, fields, docs_n) || !sized(s.dict_index, s.dict_blocks, 8) || !sized(s.key_order, docs_n, 4) {
            return Err(bad());
        }
        let mut s = s;
        // The attribute columns: how many, then per column its name, kind and bytes.
        let mut at = offset(u64_at(&s.map, 160)).filter(|&at| within(at, 4)).ok_or_else(bad)?;
        let count = u32_at(&s.map, at) as usize;
        at += 4;
        for _ in 0..count {
            if !within(at, 2) {
                return Err(bad());
            }
            let len = u16::from_le_bytes([s.map[at], s.map[at + 1]]) as usize;
            if !within(at + 2, len + 9) {
                return Err(bad());
            }
            let name = String::from_utf8_lossy(&s.map[at + 2..at + 2 + len]).into_owned();
            at += 2 + len;
            let kind = Kind::from_u8(s.map[at]).ok_or_else(bad)?;
            let bytes = offset(u64_at(&s.map, at + 1)).ok_or_else(bad)?;
            at += 9;
            if !within(at, bytes) {
                return Err(bad());
            }
            s.attrs.push((name, kind, at));
            let layout = if summed { Some(crate::attrs::Layout::parse(kind, &s.map[..body_end], at, bytes, docs_n).ok_or_else(bad)?) } else { None };
            s.layouts.push(layout);
            at += bytes;
        }
        let vat = offset(u64_at(&s.map, 168)).ok_or_else(bad)?;
        if vat != 0 {
            s.vectors.push(Some(vector_section(&s.map, vat, version, docs_n, body_end, path)?));
        }
        // Version 10: the extension directory, and in it the other fields' vector sections, all
        // in the body (what the checksums cover).
        let ext = if version >= 10 { offset(u64_at(&s.map, 192)).ok_or_else(|| damaged("its extension directory is not one"))? } else { 0 };
        if ext != 0 {
            if !ext.is_multiple_of(8) || ext < HEADER || !within(ext, 8) || &s.map[ext..ext + 4] != EXTS_MAGIC {
                return Err(damaged("its extension directory is not one"));
            }
            let entries = u32_at(&s.map, ext + 4) as usize;
            if !entries.checked_mul(EXT_ENTRY).is_some_and(|len| within(ext + 8, len)) {
                return Err(damaged("its extension directory is cut short"));
            }
            for e in 0..entries {
                let at = ext + 8 + e * EXT_ENTRY;
                let tag: [u8; 4] = s.map[at..at + 4].try_into().unwrap();
                let flags = u32_at(&s.map, at + 4);
                let place = offset(u64_at(&s.map, at + 8)).zip(offset(u64_at(&s.map, at + 16))).filter(|&(offset, len)| offset >= HEADER && within(offset, len));
                let Some((offset, len)) = place else {
                    return Err(damaged(&format!("its extension {:?} is cut short", String::from_utf8_lossy(&tag))));
                };
                if &tag != VECS {
                    // An extension of a newer hinny: one that changes what the segment means is
                    // refused, one that only adds to it is left alone.
                    if flags & EXT_REQUIRED != 0 {
                        return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("segment {} needs the extension {:?}, which this hinny doesn't know", path.display(), String::from_utf8_lossy(&tag))));
                    }
                    continue;
                }
                let fields = if len >= 4 { u32_at(&s.map, offset) as usize } else { usize::MAX };
                if !offset.is_multiple_of(8) || !fields.checked_mul(16).and_then(|n| n.checked_add(4)).is_some_and(|n| n <= len) {
                    return Err(damaged("its vector fields are cut short"));
                }
                for i in 0..fields {
                    let field = u32_at(&s.map, offset + 4 + i * 16) as usize;
                    let section = self::offset(u64_at(&s.map, offset + 12 + i * 16)).unwrap_or(0);
                    if field == 0 || field >= crate::index::MAX_VECTOR_FIELDS || section == 0 || s.vectors.get(field).is_some_and(Option::is_some) {
                        return Err(damaged("its vector fields are not as they should be"));
                    }
                    if s.vectors.len() <= field {
                        s.vectors.resize(field + 1, None);
                    }
                    s.vectors[field] = Some(vector_section(&s.map, section, version, docs_n, body_end, path)?);
                }
            }
        }
        s.rotation = (0..s.vectors.len()).map(|_| std::sync::OnceLock::new()).collect();
        s.router = (0..s.vectors.len()).map(|_| std::sync::OnceLock::new()).collect();
        let sat = if s.wide { offset(u64_at(&s.map, 176)).ok_or_else(bad)? } else { 0 };
        if sat != 0 {
            if !sat.is_multiple_of(8) || !within(sat, 8) {
                return Err(bad());
            }
            let n = u32_at(&s.map, sat) as usize;
            let refs = n.checked_mul(8).and_then(|ids| ids.checked_add(sat + 8)).ok_or_else(bad)?;
            if !docs_n.checked_mul(16).is_some_and(|len| within(refs, len)) {
                return Err(bad());
            }
            let dir = path.parent().unwrap_or(Path::new("."));
            for i in 0..n {
                let id = u64_at(&s.map, sat + 8 + i * 8);
                s.blobs.push((id, std::sync::Arc::new(Blob::open(&blob::path(dir, id))?)));
            }
            s.refs = refs;
        }
        // Queries jump around the posting lists.
        unsafe { madvise_random(s.map.as_ptr(), s.map.len()) };
        Ok(s)
    }

    /// Reads the whole file against the checksums written with it: an error names the first
    /// mebibyte that differs. Segments from before version 8 have none, and pass.
    pub fn verify(&self) -> std::io::Result<()> {
        let Some((at, _)) = self.sums else { return Ok(()) };
        self.map[HEADER..at].par_chunks(SUM_CHUNK).enumerate().try_for_each(|(i, chunk)| {
            if crc32fast::hash(chunk) == u32_at(&self.map, at + 12 + i * 4) {
                return Ok(());
            }
            let from = HEADER + i * SUM_CHUNK;
            Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("bytes {from} to {} don't match their checksum", from + chunk.len())))
        })
    }

    /// Whether the file carries checksums for `verify` to check (version 8 on).
    pub fn has_checksums(&self) -> bool {
        self.sums.is_some()
    }

    /// The blob files this segment points into, to read (`Blob::verify`).
    pub fn blob_files(&self) -> impl Iterator<Item = (u64, &Blob)> + '_ {
        self.blobs.iter().map(|(id, b)| (*id, &**b))
    }

    fn slice<T>(&self, at: usize, len: usize) -> &[T] {
        // Arrays in the vector section are 16-byte aligned in the file, and the map is page
        // aligned; `vector_section` refused a segment where one isn't, or where one doesn't end
        // inside the map.
        debug_assert!(at.is_multiple_of(std::mem::align_of::<T>()));
        debug_assert!(len.checked_mul(std::mem::size_of::<T>()).and_then(|n| n.checked_add(at)).is_some_and(|end| end <= self.map.len()));
        unsafe { std::slice::from_raw_parts(self.map.as_ptr().add(at) as *const T, len) }
    }

    /// A vector field's section, if this segment has vectors of it.
    fn section(&self, field: usize) -> Option<VectorSection> {
        self.vectors.get(field).copied().flatten()
    }

    /// How many vector fields this segment has room for: one past the last it holds vectors of
    /// (0: none).
    pub fn vector_fields(&self) -> usize {
        self.vectors.len()
    }

    /// A vector field's dimensions, if this segment has vectors of it.
    pub fn vector_dims(&self, field: usize) -> Option<usize> {
        self.section(field).map(|v| v.dims)
    }

    /// How many vectors of a field this segment holds.
    pub fn vector_count(&self, field: usize) -> usize {
        self.section(field).map_or(0, |v| v.count)
    }

    /// How a field's vectors are compared here, if it has vectors of it (cosine for every
    /// segment from before there were other metrics).
    pub fn vector_metric(&self, field: usize) -> Option<vector::Metric> {
        self.section(field).map(|v| v.metric)
    }

    /// A field's rotation alone, without the scan caches `vector_view` builds (for a query that
    /// may compare exactly instead).
    pub fn rotation(&self, field: usize) -> Option<&vector::Rotation> {
        let v = self.section(field)?;
        Some(self.rotation[field].get_or_init(|| vector::Rotation::of_width(v.dims, v.padded, v.seed)))
    }

    /// What a search's plan needs to know of a field's vector index here, without opening it:
    /// its measured probe budgets (none measured: `by_depth[0]` is 0), the budget for the ten
    /// nearest, its clusters and its vectors.
    pub fn vector_budgets(&self, field: usize) -> Option<(vector::Budgets, usize, usize, usize)> {
        self.section(field).map(|v| (v.budgets, v.nprobe, v.clusters, v.count))
    }

    /// The generation a field's lists here are of, with its centroids, for building another
    /// segment into it or searching it together with others of it. None for a segment of one
    /// cluster and for segments from before version 8 (clusters of their own).
    pub fn vector_generation(&self, field: usize) -> Option<vector::Generation<'_>> {
        let v = self.section(field).filter(|v| v.generation != 0 && v.clusters > 1)?;
        Some(vector::Generation { id: v.generation, trained_on: v.trained_on, nprobe: v.nprobe as u32, budgets: v.budgets, padded: v.padded, centroids: self.slice(v.centroids, v.clusters * v.padded) })
    }

    /// A document's vector of a field as this segment's lists hold it: its list, its code (into
    /// `code`), its factors, and for dot product how many times its centroid it holds (0
    /// otherwise). For a merge into the same generation, which copies them.
    pub fn vector_coded(&self, field: usize, doc: u32, code: &mut [u64]) -> Option<(u32, vector::Pre, f32)> {
        let v = self.section(field).filter(|v| v.by_code)?;
        let j = *self.slice::<u32>(v.rows, self.docs as usize).get(doc as usize)? as usize;
        if j == u32::MAX as usize {
            return None;
        }
        let offsets = self.slice::<u32>(v.offsets, v.clusters + 1);
        let list = offsets.partition_point(|&o| o as usize <= j) - 1;
        let starts = self.slice::<u32>(v.starts, v.clusters + 1);
        let block = v.padded * 4;
        let blocks = self.slice::<u8>(v.blocks, v.block_count * block);
        vector::unblock(&blocks[starts[list] as usize * block..], block, j - offsets[list] as usize, code);
        let along = if v.along != 0 { self.slice::<f32>(v.along, v.count)[j] } else { 0.0 };
        Some((list as u32, self.slice::<vector::Pre>(v.pre, v.count)[j], along))
    }

    /// The groups a field's centroids are in, for a search of segments that all have the same:
    /// those one of them has made, or made of the first's and kept by it. None with too few
    /// centroids for groups (`router::ROUTED`).
    pub(crate) fn router<'a>(mut segments: impl Iterator<Item = &'a Segment> + Clone, field: usize) -> Option<&'a Router> {
        if let Some(made) = segments.clone().find_map(|s| s.router.get(field)?.get()) {
            return Some(made);
        }
        let first = segments.next()?;
        let v = first.section(field)?;
        let kept = first.router.get(field)?;
        // Made before the cell is asked to keep them, not inside `get_or_init`: making them waits for
        // other threads, and one that waits may take up another search, which would then wait for
        // this one. (So two searches may both make them, and the first's are kept.)
        let router = Router::new(first.slice(v.centroids, v.clusters * v.padded), v.padded)?;
        Some(kept.get_or_init(|| router))
    }

    /// Memory its vector scan caches take, once a search built them (FastScan's blocks and the
    /// per-vector factors): about 16 + dimensions / 8 bytes a vector for a segment from before
    /// version 8, and nothing since (a search reads them from the file) but the groups of its
    /// centroids where there are over 2,048 (`router`).
    pub fn vector_cache_bytes(&self) -> usize {
        let groups: usize = self.router.iter().filter_map(|r| r.get()).map(Router::size).sum();
        groups + self.blocked.get().map_or(0, |b| b.bytes.len() + b.starts.len() * 4) + self.pre.get().map_or(0, |p| p.len() * std::mem::size_of::<vector::Pre>())
    }

    /// A field's vector index here, for searching.
    pub fn vector_view(&self, field: usize) -> Option<vector::View<'_>> {
        let v = self.section(field)?;
        // As stored (version 8 on), or laid out in memory the first time (before, when there
        // was only the first field).
        let (pre, blocks, starts): (&[vector::Pre], &[u8], &[u32]) = if v.by_code {
            (self.slice(v.pre, v.count), self.slice(v.blocks, v.block_count * v.padded * 4), self.slice(v.starts, v.clusters + 1))
        } else {
            let blocked = self.blocked.get_or_init(|| vector::Blocked::new(self.slice(v.codes, v.count * (v.padded / 64)), self.slice(v.offsets, v.clusters + 1), v.padded / 64));
            let pre = self.pre.get_or_init(|| vector::Pre::all(self.slice(v.norms, v.count), self.slice(v.ips, v.count), self.slice(v.codes, v.count * (v.padded / 64)), v.padded / 64));
            (&pre[..], &blocked.bytes[..], &blocked.starts[..])
        };
        Some(vector::View {
            rotation: self.rotation[field].get_or_init(|| vector::Rotation::of_width(v.dims, v.padded, v.seed)),
            centroids: self.slice(v.centroids, v.clusters * v.padded),
            radius: self.slice(v.radius, v.clusters),
            offsets: self.slice(v.offsets, v.clusters + 1),
            docs: self.slice(v.docs, v.count),
            pre,
            blocks,
            starts,
            block: v.padded * 4,
            rows: self.slice(v.rows, self.docs as usize),
            by_code: v.by_code,
            full: self.rows_of(v),
            nprobe: v.nprobe,
            budgets: v.budgets,
            metric: v.metric,
            along: if v.along != 0 { self.slice(v.along, v.count) } else { &[] },
            longest: if v.longest != 0 { self.slice(v.longest, v.clusters) } else { &[] },
            list_spans: if v.list_spans != 0 { self.slice(v.list_spans, v.clusters) } else { &[] },
            block_spans: if v.block_spans != 0 { self.slice(v.block_spans, v.block_count) } else { &[] },
            summaries: v.summaries.map_or_else(SummariesRef::default, |s| SummariesRef {
                starts: self.slice(s.starts, v.clusters + 1),
                axes: self.slice(s.axes, s.count),
                directions: self.slice(s.directions, s.count * v.padded),
                radius: self.slice(s.radius, v.clusters),
                centroid_sq: self.slice(s.centroid_sq, v.clusters),
            }),
        })
    }

    fn rows_of(&self, v: VectorSection) -> vector::Rows<'_> {
        if v.half { vector::Rows::F16(self.slice(v.full, v.count * v.dims)) } else { vector::Rows::F32(self.slice(v.full, v.count * v.dims)) }
    }

    /// The cluster a document's vector of a field is in (for explaining misses: a scan of every
    /// vector).
    pub fn vector_cluster(&self, field: usize, doc: u32) -> Option<u32> {
        let v = self.section(field)?;
        let j = self.slice::<u32>(v.docs, v.count).iter().position(|&d| d == doc)?;
        let offsets = self.slice::<u32>(v.offsets, v.clusters + 1);
        Some((offsets.partition_point(|&o| o as usize <= j) - 1) as u32)
    }

    /// A document's vector of a field at the precision it is kept (as its metric stored it:
    /// normalized for cosine).
    pub fn vector(&self, field: usize, doc: u32) -> Option<Vec<f32>> {
        let v = self.section(field)?;
        let row = *self.slice::<u32>(v.rows, self.docs as usize).get(doc as usize)?;
        (row != u32::MAX).then(|| self.rows_of(v).row(row as usize, v.dims))
    }

    /// A document's vector of a field where the segment keeps it (f16 rows, or f32 before
    /// version 7).
    pub fn vector_ref(&self, field: usize, doc: u32) -> Option<vector::VectorRef<'_>> {
        let v = self.section(field)?;
        let row = *self.slice::<u32>(v.rows, self.docs as usize).get(doc as usize)? as usize;
        (row != u32::MAX as usize).then(|| match self.rows_of(v) {
            vector::Rows::F32(f) => vector::VectorRef::F32(&f[row * v.dims..(row + 1) * v.dims]),
            vector::Rows::F16(h) => vector::VectorRef::F16(&h[row * v.dims..(row + 1) * v.dims]),
            vector::Rows::Refs(r) => r[row].1,
        })
    }

    /// Whether a document has a vector of a field.
    pub fn has_vector(&self, field: usize, doc: u32) -> bool {
        self.section(field).is_some_and(|v| self.slice::<u32>(v.rows, self.docs as usize).get(doc as usize).is_some_and(|&r| r != u32::MAX))
    }

    /// What a field's metric orders by (`vector::Metric`: the squared distance from `q`, or for
    /// dot product the product, negated) for every vector of it `keep` keeps: `each(document,
    /// key)`, in the order the rows are stored, so that scoring everything reads the file front
    /// to back (by cluster since version 8, by document before).
    pub fn vector_keys(&self, field: usize, q: &[f32], mut keep: impl FnMut(u32) -> bool, mut each: impl FnMut(u32, f32)) {
        let Some(v) = self.section(field) else { return };
        let rows = self.rows_of(v);
        // (The metric is asked once, not for every row: with the question in the loop, scoring
        // a million rows by distance took 1% longer than before there was another metric.)
        if v.metric == vector::Metric::Dot {
            for (row, &doc) in self.slice::<u32>(v.docs, v.count).iter().enumerate() {
                if keep(doc) {
                    each(doc, -rows.dot(q, row, v.dims));
                }
            }
        } else if v.by_code {
            for (row, &doc) in self.slice::<u32>(v.docs, v.count).iter().enumerate() {
                if keep(doc) {
                    each(doc, rows.dist2(q, row, v.dims));
                }
            }
        } else {
            for (doc, &row) in self.slice::<u32>(v.rows, self.docs as usize).iter().enumerate() {
                if row != u32::MAX && keep(doc as u32) {
                    each(doc as u32, rows.dist2(q, row as usize, v.dims));
                }
            }
        }
    }

    /// What a field's metric orders a document's vector of it by against `q`, if it has one.
    pub fn vector_key(&self, field: usize, doc: u32, q: &[f32]) -> Option<f32> {
        let v = self.section(field)?;
        let row = *self.slice::<u32>(v.rows, self.docs as usize).get(doc as usize)?;
        (row != u32::MAX).then(|| self.rows_of(v).key(v.metric, q, row as usize, v.dims))
    }

    /// The attribute columns (name, kind), in column order.
    /// Where a passage's stored text is, if it has some.
    pub fn text_ref(&self, doc: u32) -> Option<TextRef> {
        if self.blobs.is_empty() {
            return None;
        }
        let at = self.refs + doc as usize * 16;
        let i = u32_at(&self.map, at);
        let (id, _) = self.blobs.get(i as usize)?;
        Some(TextRef { blob: *id, inner: u32_at(&self.map, at + 4), block: u64_at(&self.map, at + 8) })
    }

    /// Stored text for a passage, in field order.
    pub fn stored(&self, doc: u32) -> Option<Vec<String>> {
        let r = self.text_ref(doc)?;
        self.blobs.iter().find(|(id, _)| *id == r.blob)?.1.read(r)
    }

    /// The blob files this segment points into, with their record counts.
    pub fn blobs(&self) -> impl Iterator<Item = (u64, u64)> + '_ {
        self.blobs.iter().map(|(id, b)| (*id, b.records))
    }

    /// Which of `blobs()` holds a passage's stored text (its place in that order), if it has some.
    pub fn text_blob(&self, doc: u32) -> Option<usize> {
        if self.blobs.is_empty() {
            return None;
        }
        let i = u32_at(&self.map, self.refs + doc as usize * 16) as usize;
        (i < self.blobs.len()).then_some(i)
    }

    pub fn attr_columns(&self) -> Vec<(String, Kind)> {
        self.attrs.iter().map(|(n, k, _)| (n.clone(), *k)).collect()
    }

    /// One document's attributes, for filters.
    pub fn row(&self, doc: u32) -> SegmentRow<'_> {
        SegmentRow { seg: self, doc }
    }

    /// The documents whose integer in column `c` is in [lo, hi] (none if it isn't an integer
    /// column). One comparison per document over the mapped column, a word of bits at a time.
    fn ints(&self, c: usize, lo: i64, hi: i64) -> Option<Bitmap> {
        let &(_, kind, at) = self.attrs.get(c)?;
        // (A column of floats is one of integers here: `attrs::float_code`.)
        if matches!(kind, Kind::Str | Kind::Tags) {
            return None;
        }
        let n = self.docs as usize;
        let words = match &self.layouts[c] {
            Some(layout) => match layout.codes_between(lo, hi) {
                Some((first, last)) => layout.in_range(&self.map, first, last),
                None => return Some(Bitmap::new(n)),
            },
            None => in_range(&self.map[at..at + n * 8], lo, hi),
        };
        Some(Bitmap::of_words(n, words))
    }

    /// The documents whose integer in column `c` is one of `values` (none if it isn't an integer
    /// column stored as codes: version 8 on).
    fn ints_among(&self, c: usize, values: &[Value]) -> Option<Bitmap> {
        let layout = self.layouts.get(c)?.as_ref().filter(|l| l.kind == Kind::Int)?;
        let mut codes: Vec<u64> = values.iter().filter_map(|v| match v {
            Value::Int(x) if *x != NO_INT => layout.codes_between(*x, *x).map(|(code, _)| code),
            _ => None,
        }).collect();
        codes.sort_unstable();
        codes.dedup();
        let words = layout.in_runs(&self.map, &crate::attrs::runs_of(&codes));
        Some(Bitmap::of_words(self.docs as usize, words))
    }

    /// The documents whose string in column `c` is one `wanted` accepts, or one of whose tags
    /// is (none if it isn't a column of strings stored with a dictionary: version 8 on). The
    /// strings are found in the dictionary, where each is once and in order (one by binary
    /// search, a prefix as the ranges that start with it, a part by one pass over the
    /// dictionary's bytes), and the documents by their codes (tags: from the documents kept
    /// with each).
    fn strings(&self, c: usize, wanted: Wanted<'_>) -> Option<Bitmap> {
        use crate::attrs::{INTO_ASCII, lower, runs_of};
        let layout = self.layouts.get(c)?.as_ref().filter(|l| matches!(l.kind, Kind::Str | Kind::Tags))?;
        if layout.kind == Kind::Tags && matches!(wanted, Wanted::Any) {
            return Some(Bitmap::of_words(self.docs as usize, layout.tagged(&self.map)));
        }
        // The codes of the strings `accepts` accepts, one string at a time: for what the
        // dictionary's bytes don't answer as they are.
        let each = |accepts: &dyn Fn(&str) -> bool| {
            let mut codes = Vec::new();
            layout.each_string(&self.map, |code, s| {
                if accepts(s) {
                    codes.push(code);
                }
            });
            codes
        };
        let runs = match wanted {
            Wanted::Any if layout.top == 0 => Vec::new(),
            Wanted::Any => vec![(1, layout.top)],
            Wanted::Exactly(values) => {
                let mut codes: Vec<u64> = values.iter().filter_map(|v| layout.find(&self.map, v)).collect();
                codes.sort_unstable();
                codes.dedup();
                runs_of(&codes)
            }
            Wanted::Starting(p) if p.is_ascii() => layout.starting_with(&self.map, p),
            // A prefix or a part with a character outside ASCII: only strings with one can have
            // it, lowercased as `Bound::matches` does.
            Wanted::Starting(p) => runs_of(&each(&|s| !s.is_ascii() && lower(s).starts_with(p))),
            Wanted::Containing("") => vec![(1, layout.top)].into_iter().filter(|_| layout.top > 0).collect(),
            Wanted::Containing(p) if p.is_ascii() => {
                let mut codes = layout.containing(&self.map, p);
                if layout.into_ascii {
                    // Strings whose lowercase has ASCII their bytes don't.
                    codes.extend(each(&|s| !s.is_ascii() && s.contains(INTO_ASCII) && lower(s).contains(p)));
                    codes.sort_unstable();
                    codes.dedup();
                }
                runs_of(&codes)
            }
            Wanted::Containing(p) => runs_of(&each(&|s| !s.is_ascii() && lower(s).contains(p))),
            // With case: only among the strings that start as the pattern does. Without: every
            // string, lowercased as `Bound::matches` does.
            Wanted::Matching(p, false) => {
                let (first, end) = layout.with_prefix(&self.map, crate::attrs::glob_prefix(p));
                runs_of(&(first..end).filter(|&code| layout.string(&self.map, code).is_some_and(|s| crate::attrs::glob(s, p))).collect::<Vec<_>>())
            }
            Wanted::Matching(p, true) => runs_of(&each(&|s| crate::attrs::glob(&lower(s), p))),
        };
        let words = if layout.kind == Kind::Tags { layout.having(&self.map, &runs) } else { layout.in_runs(&self.map, &runs) };
        Some(Bitmap::of_words(self.docs as usize, words))
    }

    /// The documents `bound` matches, if a sample of 256 says there are at most about `most`.
    pub fn matching_at_most(&self, bound: &Bound, most: usize) -> Option<std::sync::Arc<Bitmap>> {
        (self.sample_share(bound) * self.docs as f64 <= 2.0 * most as f64).then(|| self.matching_kept(bound))
    }

    /// `matching`, remembered. A segment doesn't change, so the documents a condition matches
    /// don't either, and a filter that is asked again (a tenant's, an owner's, a kind's: most
    /// are) costs finding it among those kept, not a pass over its column. Kept are the
    /// `KEPT_FILTERS` conditions asked about most recently, a bit a document each: conditions
    /// on one column, so "this owner and since yesterday" keeps the owner's however the date
    /// moves; ranges aren't kept (a pass over a column of integers is the cheapest there is,
    /// and their ends are rarely the same twice). What's kept goes when the segment does.
    pub fn matching_kept(&self, bound: &Bound) -> std::sync::Arc<Bitmap> {
        use std::sync::Arc;
        let n = self.docs as usize;
        match bound {
            Bound::And(bs) if !bs.is_empty() => bs[1..].iter().fold(self.matching_kept(&bs[0]), |m, b| Arc::new(m.and(&self.matching_kept(b)))),
            Bound::Or(bs) if !bs.is_empty() => bs[1..].iter().fold(self.matching_kept(&bs[0]), |m, b| Arc::new(m.or(&self.matching_kept(b)))),
            Bound::Not(b) => Arc::new(self.matching_kept(b).not(n)),
            Bound::Range(..) | Bound::And(_) | Bound::Or(_) => Arc::new(self.matching(bound)),
            _ => {
                {
                    let mut kept = self.kept.lock().unwrap_or_else(|e| e.into_inner());
                    if let Some(i) = kept.iter().position(|(b, _)| b == bound) {
                        // To the front: the last asked about is the last to go.
                        kept[..=i].rotate_right(1);
                        return kept[0].1.clone();
                    }
                }
                // Not while others wait: two that ask at once both look, and one is kept.
                let bits = Arc::new(self.matching(bound));
                let mut kept = self.kept.lock().unwrap_or_else(|e| e.into_inner());
                if !kept.iter().any(|(b, _)| b == bound) {
                    kept.insert(0, (bound.clone(), bits.clone()));
                    kept.truncate(KEPT_FILTERS);
                }
                bits
            }
        }
    }

    /// How many conditions' documents are kept (`matching_kept`), and the bytes they take.
    pub fn kept_filters(&self) -> (usize, usize) {
        let kept = self.kept.lock().unwrap_or_else(|e| e.into_inner());
        (kept.len(), kept.len() * (self.docs as usize).div_ceil(64) * 8)
    }

    /// The share of documents `bound` matches, in a sample of 256 spread over the segment.
    pub fn sample_share(&self, bound: &Bound) -> f64 {
        let n = self.docs as usize;
        let step = (n / 256).max(1);
        let sampled = n.div_ceil(step);
        let hits = (0..n).step_by(step).filter(|&d| bound.matches(&self.row(d as u32))).count();
        hits as f64 / sampled.max(1) as f64
    }

    /// Whether `matching` answers `bound` from columns alone, no document read one at a time:
    /// everything but conditions on a string column from before version 8. Then it costs a
    /// fraction of a millisecond per million documents, whatever share of them passes.
    pub fn by_column(&self, bound: &Bound) -> bool {
        let coded = |c: &usize| self.layouts.get(*c).is_some_and(|l| l.is_some());
        match bound {
            Bound::Eq(Some((c, Kind::Str | Kind::Tags)), Value::Str(_)) | Bound::Exists(Some((c, Kind::Str | Kind::Tags))) | Bound::Prefix(Some(c), _) | Bound::Contains(Some(c), _) | Bound::Glob(Some(c), ..) => coded(c),
            Bound::In(Some((c, Kind::Str | Kind::Tags)), values) => values.is_empty() || coded(c),
            Bound::And(bs) | Bound::Or(bs) => bs.iter().all(|b| self.by_column(b)),
            Bound::Not(b) => self.by_column(b),
            _ => true,
        }
    }

    /// The documents `bound` matches. Conditions on a column are checked a column at a time, on
    /// its codes (integers: a compare per document, which vectorizes; strings: looked up in the
    /// dictionary, then a compare per document with their codes); what's left, a document at a
    /// time through `Row` (five times as long for integers; for strings, every document's
    /// string instead of the dictionary): string columns from before version 8, and values of a
    /// kind the column isn't.
    pub fn matching(&self, bound: &Bound) -> Bitmap {
        let n = self.docs as usize;
        let fast = match bound {
            Bound::Eq(Some((c, Kind::Int)), Value::Int(x)) if *x != NO_INT => self.ints(*c, *x, *x),
            Bound::Range(Some(c), lo, hi) => self.ints(*c, lo.unwrap_or(NO_INT + 1).max(NO_INT + 1), hi.unwrap_or(i64::MAX)),
            Bound::Exists(Some((c, Kind::Int))) => self.ints(*c, NO_INT + 1, i64::MAX),
            Bound::In(Some((c, Kind::Int)), values) if !values.is_empty() => self.ints_among(*c, values).or_else(|| {
                let each: Option<Vec<Bitmap>> = values.iter().map(|v| match v {
                    Value::Int(x) if *x != NO_INT => self.ints(*c, *x, *x),
                    _ => Some(Bitmap::new(n)),
                }).collect();
                each.map(|each| each[1..].iter().fold(each[0].clone(), |m, b| m.or(b)))
            }),
            Bound::Eq(Some((c, Kind::Str | Kind::Tags)), Value::Str(x)) => self.strings(*c, Wanted::Exactly(&[x.as_str()])),
            Bound::In(Some((c, Kind::Str | Kind::Tags)), values) => {
                let strings: Vec<&str> = values.iter().filter_map(|v| match v {
                    Value::Str(x) => Some(x.as_str()),
                    Value::Int(_) | Value::Float(_) | Value::Tags(_) => None,
                }).collect();
                self.strings(*c, Wanted::Exactly(&strings))
            }
            Bound::Exists(Some((c, Kind::Str | Kind::Tags))) => self.strings(*c, Wanted::Any),
            // As `Bound::matches` compares: without case, the condition already lowercased.
            Bound::Prefix(Some(c), p) => self.strings(*c, Wanted::Starting(p)),
            Bound::Contains(Some(c), p) => self.strings(*c, Wanted::Containing(p)),
            Bound::Glob(Some(c), p, without_case) => self.strings(*c, Wanted::Matching(p, *without_case)),
            Bound::And(bs) if !bs.is_empty() => Some(bs[1..].iter().fold(self.matching(&bs[0]), |m, b| m.and(&self.matching(b)))),
            Bound::Or(bs) if !bs.is_empty() => Some(bs[1..].iter().fold(self.matching(&bs[0]), |m, b| m.or(&self.matching(b)))),
            Bound::And(_) => Some(Bitmap::new(n).not(n)),
            Bound::Or(_) => Some(Bitmap::new(n)),
            Bound::Not(b) => Some(self.matching(b).not(n)),
            // What no document can match: an attribute this segment doesn't have, a value of
            // another kind than the column's, one of no values.
            Bound::Eq(None, _) | Bound::In(None, _) | Bound::Range(None, ..) | Bound::Prefix(None, _) | Bound::Contains(None, _) | Bound::Glob(None, ..) | Bound::Exists(None) => Some(Bitmap::new(n)),
            Bound::Eq(Some((_, Kind::Int | Kind::Float)), _) | Bound::Eq(Some((_, Kind::Str | Kind::Tags)), Value::Int(_) | Value::Float(_) | Value::Tags(_)) => Some(Bitmap::new(n)),
            Bound::In(_, values) if values.is_empty() => Some(Bitmap::new(n)),
            _ => None,
        };
        fast.unwrap_or_else(|| Bitmap::from_words(n, |w| (0..64.min(n - w * 64)).fold(0u64, |bits, i| bits | (bound.matches(&self.row((w * 64 + i) as u32)) as u64) << i)))
    }

    /// One document's attribute values (those it has).
    pub fn attributes(&self, doc: u32) -> Vec<(String, Value)> {
        let row = self.row(doc);
        self.attrs
            .iter()
            .enumerate()
            .filter_map(|(c, (n, k, _))| {
                let v = match k {
                    Kind::Int => row.int(c).map(Value::Int),
                    Kind::Float => row.int(c).map(|x| Value::Float(crate::attrs::code_float(x))),
                    Kind::Str => row.str(c).map(|s| Value::Str(s.to_string())),
                    Kind::Tags => {
                        let mut tags = Vec::new();
                        row.some_tag(c, &mut |s| {
                            tags.push(s.to_string());
                            false
                        });
                        (!tags.is_empty()).then_some(Value::Tags(tags))
                    }
                };
                v.map(|v| (n.clone(), v))
            })
            .collect()
    }

    pub fn bytes(&self) -> &[u8] {
        &self.map
    }

    pub fn average_length(&self, field: usize) -> f32 {
        self.total_tokens[field] as f32 / self.docs.max(1) as f32
    }

    pub fn norms(&self, field: usize) -> &[u8] {
        let start = self.norms + field * self.docs as usize;
        &self.map[start..start + self.docs as usize]
    }

    pub fn length(&self, doc: u32, field: usize) -> u16 {
        if field >= self.fields {
            return 0;
        }
        let at = self.lengths + (field * self.docs as usize + doc as usize) * 2;
        u16::from_le_bytes([self.map[at], self.map[at + 1]])
    }

    pub fn key(&self, doc: u32) -> u64 {
        u64_at(&self.map, self.keys + doc as usize * 8)
    }

    pub fn version(&self, doc: u32) -> u64 {
        u64_at(&self.map, self.versions + doc as usize * 8)
    }

    pub fn passage(&self, doc: u32) -> u32 {
        u32_at(&self.map, self.passages + doc as usize * 4)
    }

    /// The `i`-th passage in the order of keys (a key's passages one after another).
    pub fn by_key(&self, i: usize) -> u32 {
        u32_at(&self.map, self.key_order + i * 4)
    }

    /// A column's codes, zones and dictionary (version 8 on), with the bytes they are in.
    pub fn codes(&self, c: usize) -> Option<(&crate::attrs::Layout, &[u8])> {
        Some((self.layouts.get(c)?.as_ref()?, &self.map[..]))
    }

    /// An integer column's (version 8 on).
    pub fn int_codes(&self, c: usize) -> Option<(&crate::attrs::Layout, &[u8])> {
        self.codes(c).filter(|(l, _)| l.kind == Kind::Int)
    }

    /// Whether some key has more than one passage here (live or deleted): neighbours in key order.
    pub fn repeats_keys(&self) -> bool {
        *self.repeats.get_or_init(|| {
            let order = |i: usize| u32_at(&self.map, self.key_order + i * 4);
            (1..self.docs as usize).any(|i| self.key(order(i - 1)) == self.key(order(i)))
        })
    }

    /// The passages of one key (an email, a file).
    pub fn docs_with_key(&self, key: u64) -> Vec<u32> {
        let order = |i: usize| u32_at(&self.map, self.key_order + i * 4);
        let (mut lo, mut hi) = (0, self.docs as usize);
        while lo < hi {
            let mid = (lo + hi) / 2;
            if self.key(order(mid)) < key { lo = mid + 1 } else { hi = mid }
        }
        let mut out = Vec::new();
        while lo < self.docs as usize && self.key(order(lo)) == key {
            out.push(order(lo));
            lo += 1;
        }
        out
    }

    pub fn term_count(&self) -> usize {
        self.terms
    }

    fn block_at(&self, b: usize) -> usize {
        u64_at(&self.map, self.dict_index + b * 8) as usize
    }

    /// A dictionary block's first key (field byte, then the term).
    fn first_key(&self, b: usize) -> &[u8] {
        let mut at = self.block_at(b);
        let len = varint(&self.map, &mut at) as usize;
        &self.map[at..at + len]
    }

    /// The last dictionary block whose first key is ≤ `key` (where `key` would be).
    fn block_for(&self, key: &[u8]) -> usize {
        let (mut lo, mut hi) = (0, self.dict_blocks);
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            if self.first_key(mid) <= key { lo = mid } else { hi = mid }
        }
        lo
    }

    /// Every dictionary entry in key order.
    pub fn entries(&self) -> DictIter<'_> {
        DictIter { seg: self, block: 0, i: 0, at: 0, key: Vec::with_capacity(48), postings: 0 }
    }

    /// Calls `f` with each (key, info) from `key`'s position on, in key order, until it returns false.
    fn scan(&self, key: &[u8], mut f: impl FnMut(&[u8], TermInfo) -> bool) {
        if self.dict_blocks == 0 {
            return;
        }
        let mut it = DictIter { seg: self, block: self.block_for(key), i: 0, at: 0, key: Vec::with_capacity(48), postings: 0 };
        while let Some(info) = it.next_entry() {
            if it.key.as_slice() < key {
                continue;
            }
            if !f(&it.key, info) {
                return;
            }
        }
    }

    pub fn lookup(&self, field: u8, term: &str) -> Option<TermInfo> {
        let mut key = Vec::with_capacity(term.len() + 1);
        key.push(field);
        key.extend_from_slice(term.as_bytes());
        let mut found = None;
        self.scan(&key, |k, info| {
            if k == key.as_slice() {
                found = Some(info);
            }
            false
        });
        found
    }

    /// Every term of `field` that starts with `prefix`, in term order.
    pub fn with_prefix(&self, field: u8, prefix: &str) -> Vec<(String, TermInfo)> {
        let mut key = Vec::with_capacity(prefix.len() + 1);
        key.push(field);
        key.extend_from_slice(prefix.as_bytes());
        let mut out = Vec::new();
        self.scan(&key, |k, info| {
            if !k.starts_with(&key) {
                return false;
            }
            out.push((String::from_utf8_lossy(&k[1..]).into_owned(), info));
            true
        });
        out
    }

    /// A whole posting list: documents and term frequencies.
    pub fn read_list(&self, info: TermInfo) -> (Vec<u32>, Vec<u32>) {
        let list = ListView::new(&self.map, info);
        let (mut docs, mut tfs) = (Vec::with_capacity(info.df as usize), Vec::with_capacity(info.df as usize));
        let (mut d, mut t) = ([0u32; BLOCK], [0u32; BLOCK]);
        for b in 0..list.blocks() {
            let n = list.decode(b, &mut d, &mut t, true);
            docs.extend_from_slice(&d[..n]);
            tfs.extend(t[..n].iter().map(|f| f + 1));
        }
        (docs, tfs)
    }
}

pub struct SegmentRow<'a> {
    seg: &'a Segment,
    doc: u32,
}

impl Row for SegmentRow<'_> {
    #[inline]
    fn int(&self, column: usize) -> Option<i64> {
        let (_, kind, at) = self.seg.attrs.get(column)?;
        if matches!(kind, Kind::Str | Kind::Tags) {
            return None;
        }
        if let Some(layout) = &self.seg.layouts[column] {
            return layout.int(&self.seg.map, self.doc as usize);
        }
        let x = u64_at(&self.seg.map, at + self.doc as usize * 8) as i64;
        (x != NO_INT).then_some(x)
    }

    #[inline]
    fn str(&self, column: usize) -> Option<&str> {
        let (_, kind, at) = self.seg.attrs.get(column)?;
        if *kind != Kind::Str {
            return None;
        }
        if let Some(layout) = &self.seg.layouts[column] {
            return layout.string(&self.seg.map, layout.code(&self.seg.map, self.doc as usize));
        }
        let w = if self.seg.wide { 8 } else { 4 };
        let o = at + self.doc as usize * w;
        let (a, b) = if self.seg.wide { (u64_at(&self.seg.map, o) as usize, u64_at(&self.seg.map, o + 8) as usize) } else { (u32_at(&self.seg.map, o) as usize, u32_at(&self.seg.map, o + 4) as usize) };
        if a == b {
            return None;
        }
        let arena = at + (self.seg.docs as usize + 1) * w;
        std::str::from_utf8(&self.seg.map[arena + a..arena + b]).ok()
    }

    fn some_tag(&self, column: usize, is: &mut dyn FnMut(&str) -> bool) -> bool {
        let Some(layout) = self.seg.layouts.get(column).and_then(|l| l.as_ref()).filter(|l| l.kind == Kind::Tags) else { return false };
        layout.tags(&self.seg.map, self.doc as usize).any(|code| layout.string(&self.seg.map, code).is_some_and(&mut *is))
    }
}

/// Walks the dictionary in key order; `key` is the current entry's key.
pub struct DictIter<'a> {
    seg: &'a Segment,
    block: usize,
    i: usize,
    at: usize,
    pub key: Vec<u8>,
    postings: u64,
}

impl DictIter<'_> {
    pub fn next_entry(&mut self) -> Option<TermInfo> {
        let seg = self.seg;
        if self.block >= seg.dict_blocks {
            return None;
        }
        let map = &seg.map[..];
        if self.i == 0 {
            self.at = seg.block_at(self.block);
            let len = varint(map, &mut self.at) as usize;
            self.key.clear();
            self.key.extend_from_slice(&map[self.at..self.at + len]);
            self.at += len;
            self.postings = varint(map, &mut self.at);
        } else {
            let shared = varint(map, &mut self.at) as usize;
            let len = varint(map, &mut self.at) as usize;
            self.key.truncate(shared);
            self.key.extend_from_slice(&map[self.at..self.at + len]);
            self.at += len;
            self.postings += varint(map, &mut self.at);
        }
        let df = varint(map, &mut self.at) as u32;
        let last = varint(map, &mut self.at) as u32;
        let n = map[self.at];
        self.at += 1;
        let impacts = Impacts::read(map, &mut self.at, n);
        self.i += 1;
        if self.i == DICT_BLOCK.min(seg.terms - self.block * DICT_BLOCK) {
            self.block += 1;
            self.i = 0;
        }
        Some(TermInfo { field: self.key[0], df, postings: HEADER as u64 + self.postings, last, impacts })
    }
}

#[cfg(not(unix))]
unsafe fn madvise_random(_ptr: *const u8, _len: usize) {}

#[cfg(unix)]
unsafe fn madvise_random(ptr: *const u8, len: usize) {
    unsafe extern "C" {
        fn madvise(addr: *mut std::ffi::c_void, len: usize, advice: i32) -> i32;
    }
    const MADV_RANDOM: i32 = 1;
    unsafe { madvise(ptr as *mut _, len, MADV_RANDOM) };
}

#[inline]
pub(crate) fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}

#[inline]
fn u64_at(b: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(b[at..at + 8].try_into().unwrap())
}

/// A variable-byte number: 7 bits per byte, low bits first, high bit set on all but the last.
#[inline]
pub(crate) fn varint(b: &[u8], at: &mut usize) -> u64 {
    let mut v = 0u64;
    let mut shift = 0;
    loop {
        let byte = b[*at];
        *at += 1;
        v |= ((byte & 0x7f) as u64) << shift;
        if byte < 0x80 {
            return v;
        }
        shift += 7;
    }
}

pub(crate) fn put_varint(out: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        out.push((v as u8) | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

// MARK: Passages in memory

#[derive(Default, Clone)]
pub struct Postings {
    pub docs: Vec<u32>,
    pub tfs: Vec<u32>,
}

/// Passages indexed in memory: the newest passages of a live index (searched as they are, then
/// written out as a segment), and the chunks a build indexes in parallel.
pub struct MemIndex {
    pub fields: usize,
    pub postings: HashMap<Box<[u8]>, Postings, crate::hash::FxBuild>,
    /// Per field, each passage's length in words.
    pub lengths: Vec<Vec<u32>>,
    pub totals: [u64; MAX_FIELDS],
    pub keys: Vec<u64>,
    pub versions: Vec<u64>,
    pub passages: Vec<u32>,
    /// Attribute columns, one value (or none) per passage.
    pub attrs: Vec<(String, Column)>,
    /// Vectors as their field's metric stores them (normalized for cosine), per vector field,
    /// then per passage (the first passage of a document carries its vectors). A field's list
    /// is made when its first vector comes, and may be shorter than the passages: those after
    /// its end have none (`vector`).
    pub vectors: Vec<Vec<Option<std::sync::Arc<[u16]>>>>,
    /// Stored text, per passage (one per field), when the index stores text.
    pub texts: Vec<Option<std::sync::Arc<[String]>>>,
    /// How each field's text becomes terms.
    pub analyzers: Vec<Analyzer>,
    /// A term's key (field byte + term), reused between words.
    key: Vec<u8>,
}

impl MemIndex {
    pub fn new(fields: usize) -> MemIndex {
        assert!(fields <= MAX_FIELDS);
        MemIndex { fields, postings: HashMap::default(), lengths: vec![Vec::new(); fields], totals: [0; MAX_FIELDS], keys: Vec::new(), versions: Vec::new(), passages: Vec::new(), attrs: Vec::new(), vectors: Vec::new(), texts: Vec::new(), analyzers: vec![Analyzer::PLAIN; fields], key: Vec::new() }
    }

    /// `self` followed by `other`, `other`'s passages numbered after these: two memtable chunks as
    /// one (for binomial merging of a memtable's chunks).
    pub fn concat(&self, other: &MemIndex) -> MemIndex {
        let base = self.len() as u32;
        let mut m = MemIndex::with_analyzers(self.fields, &self.analyzers);
        m.postings = self.postings.clone();
        for (k, p) in &other.postings {
            let e = m.postings.entry(k.clone()).or_default();
            e.docs.extend(p.docs.iter().map(|d| d + base));
            e.tfs.extend_from_slice(&p.tfs);
        }
        for f in 0..self.fields {
            m.lengths[f] = self.lengths[f].clone();
            m.lengths[f].extend_from_slice(&other.lengths[f]);
            m.totals[f] = self.totals[f] + other.totals[f];
        }
        m.keys = [&self.keys[..], &other.keys[..]].concat();
        m.versions = [&self.versions[..], &other.versions[..]].concat();
        m.passages = [&self.passages[..], &other.passages[..]].concat();
        m.vectors = (0..self.vectors.len().max(other.vectors.len()))
            .map(|f| match (self.vectors.get(f).filter(|v| !v.is_empty()), other.vectors.get(f).filter(|v| !v.is_empty())) {
                (None, None) => Vec::new(),
                (mine, theirs) => {
                    let mut v = mine.cloned().unwrap_or_default();
                    v.resize(self.len(), None);
                    v.extend(theirs.into_iter().flatten().cloned());
                    v
                }
            })
            .collect();
        m.texts = self.texts.iter().chain(&other.texts).cloned().collect();
        let names: Vec<(String, Kind)> = self.attrs.iter().chain(&other.attrs).map(|(n, c)| (n.clone(), c.kind())).fold(Vec::new(), |mut v, x| {
            if !v.iter().any(|(n, _)| *n == x.0) {
                v.push(x);
            }
            v
        });
        // Columns appended whole (value by value, every string was copied again at each merge).
        for (name, kind) in names {
            let mut c = Column::new(kind);
            for (src, n) in [(self, self.len()), (other, other.len())] {
                let start = c.len();
                if let Some((_, col)) = src.attrs.iter().find(|(cn, _)| *cn == name) {
                    c.extend_from(col);
                }
                c.pad(start + n);
            }
            m.attrs.push((name, c));
        }
        m
    }

    /// An empty one whose fields are analyzed so.
    pub fn with_analyzers(fields: usize, analyzers: &[Analyzer]) -> MemIndex {
        let mut m = MemIndex::new(fields);
        for (f, a) in analyzers.iter().enumerate().take(fields) {
            m.analyzers[f] = *a;
        }
        m
    }

    pub fn len(&self) -> usize {
        self.keys.len()
    }

    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    /// Indexes one passage (`texts`: one per field; missing fields are empty); its number here.
    pub fn add(&mut self, key: u64, version: u64, passage: u32, texts: &[&str]) -> u32 {
        self.add_with(key, version, passage, texts, &[])
    }

    /// Like `add`, with attributes. An attribute first seen here gets a column (none for the
    /// passages before); one of another kind than its column's is left out.
    pub fn add_with(&mut self, key: u64, version: u64, passage: u32, texts: &[&str], attrs: &[(String, Value)]) -> u32 {
        self.add_full(key, version, passage, texts, attrs, &[])
    }

    /// Like `add_with`, with vectors by field (as each field's metric stores them: normalized
    /// for cosine).
    pub fn add_full(&mut self, key: u64, version: u64, passage: u32, texts: &[&str], attrs: &[(String, Value)], vectors: &[(u16, Vec<f32>)]) -> u32 {
        let doc = self.keys.len() as u32;
        // In half precision, as segments keep them: half the memory, and half to read when
        // unflushed vectors are scanned. A field's list is made by its first vector and reaches
        // as far as its last (a field no passage here has a vector of takes nothing).
        for (field, v) in vectors {
            let field = *field as usize;
            if self.vectors.len() <= field {
                self.vectors.resize(field + 1, Vec::new());
            }
            let list = &mut self.vectors[field];
            list.resize(doc as usize, None);
            list.push(Some(vector::to_f16(v).into()));
        }
        self.texts.push(None);
        for (name, value) in attrs {
            if !self.attrs.iter().any(|(n, _)| n == name) {
                let mut c = Column::new(value.kind());
                c.pad(doc as usize);
                self.attrs.push((name.clone(), c));
            }
        }
        for (name, column) in &mut self.attrs {
            column.push(attrs.iter().find(|(n, _)| n == name).map(|(_, v)| v));
        }
        self.keys.push(key);
        self.versions.push(version);
        self.passages.push(passage);
        for f in 0..self.fields {
            let analyzer = self.analyzers[f];
            if analyzer.sparse {
                // Weighted terms: a term's weight (in hundredths) is its posting's frequency, a
                // term given twice the sum of its weights (as a word's repeats add up).
                let (postings, key) = (&mut self.postings, &mut self.key);
                let mut terms = 0u32;
                for (t, q) in crate::analysis::decode_sparse(texts.get(f).copied().unwrap_or("")) {
                    key.clear();
                    key.push(f as u8);
                    key.extend_from_slice(t.as_bytes());
                    let p = match postings.get_mut(&key[..]) {
                        Some(p) => p,
                        None => postings.entry(key[..].into()).or_default(),
                    };
                    if p.docs.last() == Some(&doc) {
                        *p.tfs.last_mut().unwrap() += q;
                    } else {
                        p.docs.push(doc);
                        p.tfs.push(q);
                        terms += 1;
                    }
                }
                self.lengths[f].push(terms);
                self.totals[f] += terms as u64;
                continue;
            }
            // A term's posting list ends at this document once the document has had it: counting
            // its frequency there costs a lookup per word (sorting each document's words to count
            // them, with a string comparison per step, had been a fifth of indexing).
            let (postings, key) = (&mut self.postings, &mut self.key);
            let mut words = 0u32;
            analyzer.for_each(texts.get(f).copied().unwrap_or(""), |t| {
                words += 1;
                key.clear();
                key.push(f as u8);
                key.extend_from_slice(t.as_bytes());
                match postings.get_mut(&key[..]) {
                    Some(p) if p.docs.last() == Some(&doc) => *p.tfs.last_mut().unwrap() += 1,
                    Some(p) => {
                        p.docs.push(doc);
                        p.tfs.push(1);
                    }
                    None => {
                        let p = postings.entry(key[..].into()).or_default();
                        p.docs.push(doc);
                        p.tfs.push(1);
                    }
                }
            });
            self.lengths[f].push(words);
            self.totals[f] += words as u64;
        }
        doc
    }

    pub fn get(&self, field: u8, term: &str) -> Option<&Postings> {
        let mut key = Vec::with_capacity(term.len() + 1);
        key.push(field);
        key.extend_from_slice(term.as_bytes());
        self.postings.get(key.as_slice())
    }

    /// Terms of `field` starting with `prefix`, with their document counts.
    pub fn with_prefix(&self, field: u8, prefix: &str) -> Vec<(String, u32)> {
        self.postings
            .iter()
            .filter(|(k, _)| k[0] == field && k[1..].starts_with(prefix.as_bytes()))
            .map(|(k, p)| (String::from_utf8_lossy(&k[1..]).into_owned(), p.docs.len() as u32))
            .collect()
    }

    pub fn norm_id(&self, field: usize, doc: u32) -> u8 {
        norms::id(self.lengths[field][doc as usize])
    }

    pub fn attr_columns(&self) -> Vec<(String, Kind)> {
        self.attrs.iter().map(|(n, c)| (n.clone(), c.kind())).collect()
    }

    /// A passage's vector of a field, if it has one.
    pub fn vector(&self, field: usize, doc: u32) -> Option<&std::sync::Arc<[u16]>> {
        self.vectors.get(field)?.get(doc as usize)?.as_ref()
    }

    /// The passages' vectors of a field, in order (shorter than the passages if those after have
    /// none).
    pub fn vectors_of(&self, field: usize) -> &[Option<std::sync::Arc<[u16]>>] {
        self.vectors.get(field).map_or(&[], |v| &v[..])
    }

    pub fn row(&self, doc: u32) -> MemRow<'_> {
        MemRow { mem: self, doc }
    }

    pub fn attributes(&self, doc: u32) -> Vec<(String, Value)> {
        self.attrs.iter().filter_map(|(n, c)| c.get(doc as usize).map(|v| (n.clone(), v))).collect()
    }
}

pub struct MemRow<'a> {
    mem: &'a MemIndex,
    doc: u32,
}

impl Row for MemRow<'_> {
    fn int(&self, column: usize) -> Option<i64> {
        match &self.mem.attrs.get(column)?.1 {
            Column::Int(v) | Column::Float(v) => v.get(self.doc as usize).copied().filter(|&x| x != NO_INT),
            _ => None,
        }
    }

    fn str(&self, column: usize) -> Option<&str> {
        match &self.mem.attrs.get(column)?.1 {
            Column::Str(v) => v.get(self.doc as usize).and_then(|s| s.as_deref()),
            _ => None,
        }
    }

    fn some_tag(&self, column: usize, is: &mut dyn FnMut(&str) -> bool) -> bool {
        match self.mem.attrs.get(column) {
            Some((_, Column::Tags(t))) => t.of(self.doc as usize).any(is),
            _ => false,
        }
    }
}

// MARK: Writing

/// Per passage, for the file's columns.
struct Columns<'a> {
    keys: Vec<u64>,
    versions: Vec<u64>,
    passages: Vec<u32>,
    /// Per field.
    lengths: Vec<Vec<u16>>,
    attrs: Vec<(String, Column)>,
    /// Per vector field, then per passage: its vector, if any, where it's kept (a memtable's, a
    /// segment's). A field no input has vectors of has an empty list.
    vectors: Vec<Vec<Option<vector::VectorRef<'a>>>>,
    /// Per passage: where its stored text is, if it has some.
    stored: Vec<Option<TextRef>>,
}

impl Columns<'_> {
    fn new(fields: usize) -> Self {
        Self { keys: Vec::new(), versions: Vec::new(), passages: Vec::new(), lengths: vec![Vec::new(); fields], attrs: Vec::new(), vectors: Vec::new(), stored: Vec::new() }
    }

    fn norm_ids(&self) -> Vec<Vec<u8>> {
        self.lengths.iter().map(|l| l.iter().map(|&n| norms::id(n as u32)).collect()).collect()
    }
}

/// One encoded posting list.
struct Encoded {
    bytes: Vec<u8>,
    df: u32,
    last: u32,
    impacts: Impacts,
    /// Has bit-packed blocks, read as 32-bit words: must start 4-byte aligned.
    aligned: bool,
}

/// Writes a segment term by term (lists in key order), then the dictionary and the columns.
/// A segment file as it's written: with a CRC-32 of every `SUM_CHUNK` bytes after the header.
struct Summed {
    out: BufWriter<File>,
    crc: crc32fast::Hasher,
    filled: usize,
    sums: Vec<u32>,
}

impl Summed {
    fn write_all(&mut self, mut bytes: &[u8]) -> std::io::Result<()> {
        self.out.write_all(bytes)?;
        while !bytes.is_empty() {
            let take = (SUM_CHUNK - self.filled).min(bytes.len());
            self.crc.update(&bytes[..take]);
            self.filled += take;
            bytes = &bytes[take..];
            if self.filled == SUM_CHUNK {
                self.sums.push(std::mem::take(&mut self.crc).finalize());
                self.filled = 0;
            }
        }
        Ok(())
    }

    /// The file, with the checksums of what was written after them (`at`: where they start).
    fn finish(mut self, at: u64) -> std::io::Result<BufWriter<File>> {
        if self.filled > 0 {
            self.sums.push(self.crc.finalize());
        }
        let mut tail = Vec::with_capacity(16 + self.sums.len() * 4);
        tail.extend_from_slice(&SUMS_MAGIC.to_le_bytes());
        tail.extend_from_slice(&(SUM_CHUNK as u32).to_le_bytes());
        tail.extend_from_slice(&(self.sums.len() as u32).to_le_bytes());
        for sum in &self.sums {
            tail.extend_from_slice(&sum.to_le_bytes());
        }
        tail.extend_from_slice(&crc32fast::hash(&tail).to_le_bytes());
        debug_assert_eq!(self.sums.len(), (at as usize - HEADER).div_ceil(SUM_CHUNK));
        self.out.write_all(&tail)?;
        Ok(self.out)
    }
}

struct Writer {
    out: Summed,
    pos: u64,
    dict: Vec<u8>,
    block_offsets: Vec<u64>,
    prev_key: Vec<u8>,
    prev_off: u64,
    terms: usize,
}

impl Writer {
    fn create(tmp: &Path) -> std::io::Result<Writer> {
        let mut out = BufWriter::with_capacity(8 << 20, File::create(tmp)?);
        out.write_all(&[0u8; HEADER])?;
        let out = Summed { out, crc: crc32fast::Hasher::new(), filled: 0, sums: Vec::new() };
        Ok(Writer { out, pos: HEADER as u64, dict: Vec::new(), block_offsets: Vec::new(), prev_key: Vec::new(), prev_off: 0, terms: 0 })
    }

    fn add(&mut self, key: &[u8], list: &Encoded) -> std::io::Result<()> {
        if list.aligned && self.pos % 4 != 0 {
            let pad = 4 - self.pos % 4;
            self.out.write_all(&[0u8; 4][..pad as usize])?;
            self.pos += pad;
        }
        // Offsets in the dictionary are relative to the end of the header.
        let off = self.pos - HEADER as u64;
        if self.terms % DICT_BLOCK == 0 {
            self.block_offsets.push(self.dict.len() as u64);
            put_varint(&mut self.dict, key.len() as u64);
            self.dict.extend_from_slice(key);
            put_varint(&mut self.dict, off);
        } else {
            let shared = key.iter().zip(&self.prev_key).take_while(|(a, b)| a == b).count();
            put_varint(&mut self.dict, shared as u64);
            put_varint(&mut self.dict, (key.len() - shared) as u64);
            self.dict.extend_from_slice(&key[shared..]);
            put_varint(&mut self.dict, off - self.prev_off);
        }
        put_varint(&mut self.dict, list.df as u64);
        put_varint(&mut self.dict, list.last as u64);
        self.dict.push(list.impacts.n);
        list.impacts.write(&mut self.dict);
        self.prev_key.clear();
        self.prev_key.extend_from_slice(key);
        self.prev_off = off;
        self.terms += 1;
        self.out.write_all(&list.bytes)?;
        self.pos += list.bytes.len() as u64;
        Ok(())
    }

    /// `built`: each vector field's index, if the segment has vectors of it.
    fn finish(mut self, tmp: &Path, path: &Path, fields: usize, columns: &Columns<'_>, norm_ids: &[Vec<u8>], built: Vec<Option<vector::Built>>) -> std::io::Result<()> {
        let docs = columns.keys.len();
        let put = |out: &mut Summed, pos: &mut u64, bytes: &[u8]| -> std::io::Result<u64> {
            let at = *pos;
            out.write_all(bytes)?;
            *pos += bytes.len() as u64;
            Ok(at)
        };
        let dict_index_at = self.pos;
        let index: Vec<u8> = self.block_offsets.iter().flat_map(|b| (dict_index_at + self.block_offsets.len() as u64 * 8 + b).to_le_bytes()).collect();
        let (out, pos) = (&mut self.out, &mut self.pos);
        put(out, pos, &index)?;
        put(out, pos, &self.dict)?;
        let keys_at = put(out, pos, &columns.keys.iter().flat_map(|k| k.to_le_bytes()).collect::<Vec<u8>>())?;
        let versions_at = put(out, pos, &columns.versions.iter().flat_map(|k| k.to_le_bytes()).collect::<Vec<u8>>())?;
        let passages_at = put(out, pos, &columns.passages.iter().flat_map(|k| k.to_le_bytes()).collect::<Vec<u8>>())?;
        let mut order: Vec<u32> = (0..docs as u32).collect();
        order.sort_by_key(|&d| (columns.keys[d as usize], d));
        let key_order_at = put(out, pos, &order.iter().flat_map(|k| k.to_le_bytes()).collect::<Vec<u8>>())?;
        let lengths_at = *pos;
        for l in &columns.lengths {
            put(out, pos, &l.iter().flat_map(|k| k.to_le_bytes()).collect::<Vec<u8>>())?;
        }
        let norms_at = *pos;
        for n in norm_ids {
            put(out, pos, n)?;
        }
        let mut section = (columns.attrs.len() as u32).to_le_bytes().to_vec();
        for (name, column) in &columns.attrs {
            let mut data = Vec::new();
            column.encode(&mut data);
            section.extend_from_slice(&(name.len() as u16).to_le_bytes());
            section.extend_from_slice(name.as_bytes());
            section.push(column.kind() as u8);
            section.extend_from_slice(&(data.len() as u64).to_le_bytes());
            section.extend_from_slice(&data);
        }
        let attrs_at = put(out, pos, &section)?;
        // A width that isn't a power of two makes it version 11, and a field past the first 10,
        // where every field's section names its metric; else another metric than cosine makes
        // it 9, which names it too.
        let extended = built.iter().skip(1).any(Option::is_some);
        let version = match built.first() {
            _ if built.iter().flatten().any(|b| !b.padded.is_power_of_two()) => VERSION,
            _ if extended => FIELDS_VERSION,
            Some(Some(b)) if b.metric != vector::Metric::Cosine => METRIC_VERSION,
            _ => COSINE_VERSION,
        };
        let mut sections: Vec<(usize, u64)> = Vec::new();
        for (field, built) in built.into_iter().enumerate() {
            let Some(built) = built else { continue };
            let at = write_vectors(out, pos, docs, &columns.vectors[field], built, version >= METRIC_VERSION)?;
            sections.push((field, at));
        }
        let vectors_at = sections.iter().find(|(f, _)| *f == 0).map_or(0, |(_, at)| *at);
        // The other fields' sections, named by the extension directory, which the header points
        // to: both before the checksums, so `verify` reads them too.
        let mut extensions_at = 0u64;
        if extended {
            let others: Vec<&(usize, u64)> = sections.iter().filter(|(f, _)| *f != 0).collect();
            let mut vecs = (others.len() as u32).to_le_bytes().to_vec();
            for (field, at) in others {
                vecs.extend_from_slice(&(*field as u32).to_le_bytes());
                vecs.extend_from_slice(&0u32.to_le_bytes());
                vecs.extend_from_slice(&at.to_le_bytes());
            }
            let pad = pos.next_multiple_of(8) - *pos;
            put(out, pos, &vec![0u8; pad as usize])?;
            let vecs_at = put(out, pos, &vecs)?;
            let pad = pos.next_multiple_of(8) - *pos;
            put(out, pos, &vec![0u8; pad as usize])?;
            let mut directory = EXTS_MAGIC.to_vec();
            directory.extend_from_slice(&1u32.to_le_bytes());
            directory.extend_from_slice(VECS);
            directory.extend_from_slice(&EXT_REQUIRED.to_le_bytes());
            directory.extend_from_slice(&vecs_at.to_le_bytes());
            directory.extend_from_slice(&(vecs.len() as u64).to_le_bytes());
            extensions_at = put(out, pos, &directory)?;
        }

        // Stored text: the blob files, then a reference per passage (index into them; u32::MAX for
        // none), 16 bytes each.
        let mut stored_at = 0u64;
        if columns.stored.iter().any(Option::is_some) {
            let mut ids: Vec<u64> = columns.stored.iter().flatten().map(|r| r.blob).collect();
            ids.sort_unstable();
            ids.dedup();
            let pad = pos.next_multiple_of(8) - *pos;
            put(out, pos, &vec![0u8; pad as usize])?;
            let mut section = (ids.len() as u32).to_le_bytes().to_vec();
            section.extend_from_slice(&0u32.to_le_bytes());
            for id in &ids {
                section.extend_from_slice(&id.to_le_bytes());
            }
            for r in &columns.stored {
                match r {
                    Some(r) => {
                        section.extend_from_slice(&(ids.binary_search(&r.blob).unwrap() as u32).to_le_bytes());
                        section.extend_from_slice(&r.inner.to_le_bytes());
                        section.extend_from_slice(&r.block.to_le_bytes());
                    }
                    None => section.extend_from_slice(&[0xFF, 0xFF, 0xFF, 0xFF, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
                }
            }
            stored_at = put(out, pos, &section)?;
        }

        let mut header = vec![0u8; HEADER];
        header[0..4].copy_from_slice(&MAGIC.to_le_bytes());
        header[4..8].copy_from_slice(&version.to_le_bytes());
        header[8..12].copy_from_slice(&(docs as u32).to_le_bytes());
        header[12..16].copy_from_slice(&(fields as u32).to_le_bytes());
        header[16..20].copy_from_slice(&(self.terms as u32).to_le_bytes());
        header[20..24].copy_from_slice(&(self.block_offsets.len() as u32).to_le_bytes());
        for (f, l) in columns.lengths.iter().enumerate() {
            let total: u64 = l.iter().map(|&n| n as u64).sum();
            header[24 + f * 8..32 + f * 8].copy_from_slice(&total.to_le_bytes());
        }
        for (i, v) in [dict_index_at, dict_index_at + index.len() as u64, norms_at, lengths_at, keys_at, versions_at, passages_at, key_order_at].iter().enumerate() {
            header[96 + i * 8..104 + i * 8].copy_from_slice(&v.to_le_bytes());
        }
        header[160..168].copy_from_slice(&attrs_at.to_le_bytes());
        header[168..176].copy_from_slice(&vectors_at.to_le_bytes());
        header[176..184].copy_from_slice(&stored_at.to_le_bytes());
        // The checksums of everything after the header, then the header's own.
        let pad = pos.next_multiple_of(8) - *pos;
        let sums_at = put(out, pos, &vec![0u8; pad as usize])? + pad;
        header[184..192].copy_from_slice(&sums_at.to_le_bytes());
        header[192..200].copy_from_slice(&extensions_at.to_le_bytes());
        let sum = crc32fast::hash(&header[..HEADER - 4]);
        header[HEADER - 4..].copy_from_slice(&sum.to_le_bytes());
        let mut file = self.out.finish(sums_at)?.into_inner().map_err(|e| e.into_error())?;
        file.seek(SeekFrom::Start(0))?;
        file.write_all(&header)?;
        // On disk before the manifest names it.
        file.sync_all()?;
        drop(file);
        std::fs::rename(tmp, path)
    }
}

/// Writes a vector field's section (16-byte aligned, as its arrays are) at `pos`: its header
/// (naming its metric when `with_metric`), clusters, codes, factors and rows, the rows streamed
/// from `vectors` (the field's, per passage). Where it starts.
fn write_vectors(out: &mut Summed, pos: &mut u64, docs: usize, vectors: &[Option<vector::VectorRef<'_>>], built: vector::Built, with_metric: bool) -> std::io::Result<u64> {
    let put = |out: &mut Summed, pos: &mut u64, bytes: &[u8]| -> std::io::Result<u64> {
        let at = *pos;
        out.write_all(bytes)?;
        *pos += bytes.len() as u64;
        Ok(at)
    };
    let align = |out: &mut Summed, pos: &mut u64| -> std::io::Result<()> {
        let pad = pos.next_multiple_of(16) - *pos;
        out.write_all(&vec![0u8; pad as usize])?;
        *pos += pad;
        Ok(())
    };
    let (dims, padded) = (built.dims, built.padded);
    align(out, pos)?;
    let mut head = Vec::with_capacity(32);
    for v in [dims as u32, padded as u32, built.radius.len() as u32, built.docs.len() as u32] {
        head.extend_from_slice(&v.to_le_bytes());
    }
    head.extend_from_slice(&built.seed.to_le_bytes());
    head.extend_from_slice(&built.nprobe.to_le_bytes());
    // Full-precision rows in half precision.
    head.extend_from_slice(&1u32.to_le_bytes());
    head.extend_from_slice(&built.generation.to_le_bytes());
    head.extend_from_slice(&built.trained_on.to_le_bytes());
    head.extend_from_slice(&built.budgets.measured_on.to_le_bytes());
    for b in built.budgets.by_depth {
        head.extend_from_slice(&b.to_le_bytes());
    }
    debug_assert_eq!(head.len(), VECTOR_HEADER);
    // The metric, in a segment of a version that has it (another than cosine, or several fields).
    if with_metric {
        head.extend_from_slice(&built.metric.code().to_le_bytes());
        // (Nothing is said of one cluster: it is compared exactly.)
        let summaries = if built.summaries.starts.is_empty() { 0 } else { HAS_SUMMARIES };
        head.extend_from_slice(&if built.metric == vector::Metric::Dot { HAS_SPANS | summaries } else { 0 }.to_le_bytes());
        head.resize(VECTOR_HEADER + METRIC_HEADER, 0);
    }
    let at = put(out, pos, &head)?;
    // Rows go in the codes' order: a document's row is its code's place.
    let mut rows = vec![u32::MAX; docs];
    for (row, &d) in built.docs.iter().enumerate() {
        rows[d as usize] = row as u32;
    }
    // The codes and factors as a search reads them (`vector::View`).
    let words = padded / 64;
    let blocked = vector::Blocked::new(&built.codes, &built.offsets, words);
    let pre = &built.pre;
    let f32s = |v: &[f32]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
    let u32s = |v: &[u32]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
    let mut arrays: Vec<Vec<u8>> = vec![
        f32s(&built.centroids),
        f32s(&built.radius),
        u32s(&built.offsets),
        u32s(&built.docs),
        u32s(&blocked.starts),
        blocked.bytes,
        pre.iter().flat_map(|p| [p.inv_ip, p.err, p.norm, p.ones]).flat_map(f32::to_le_bytes).collect(),
    ];
    // Dot product: each vector's share of its centroid, beside its factors, and the most of
    // that in each list.
    if built.metric == vector::Metric::Dot {
        debug_assert!(built.along.len() == built.docs.len() && built.longest.len() == built.radius.len());
        arrays.push(f32s(&built.along));
        arrays.push(f32s(&built.longest));
    }
    arrays.push(u32s(&rows));
    for a in &arrays {
        put(out, pos, a)?;
        align(out, pos)?;
    }
    drop(arrays);
    // The rows in half precision, streamed (at a million vectors, half a gigabyte).
    for &d in &built.docs {
        let v = vectors[d as usize].expect("a coded document has a vector");
        put(out, pos, &v.to_f16().iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())?;
    }
    align(out, pos)?;
    if built.metric == vector::Metric::Dot {
        for spans in [&built.list_spans, &built.block_spans] {
            put(out, pos, &spans.iter().flat_map(|s| [s.min_along, s.max_along, s.radius]).flat_map(f32::to_le_bytes).collect::<Vec<u8>>())?;
            align(out, pos)?;
        }
        if !built.summaries.starts.is_empty() {
            let s = &built.summaries;
            let axes: Vec<f32> = s.axes.iter().flat_map(|a| [a.scale, a.min, a.max]).collect();
            let directions: Vec<u8> = s.directions.iter().map(|&d| d as u8).collect();
            for array in [u32s(&s.starts), f32s(&axes), directions, f32s(&s.radius), f32s(&s.centroid_sq)] {
                put(out, pos, &array)?;
                align(out, pos)?;
            }
        }
    }
    Ok(at)
}

/// Encodes one posting list (documents ascending, frequencies ≥ 1).
fn encode(docs: &[u32], tfs: &[u32], norm_ids: &[u8]) -> Encoded {
    let headers = docs.len() >= BLOCK;
    let blocks = docs.len().div_ceil(BLOCK);
    let mut fronts: Vec<Impacts> = Vec::with_capacity(blocks);
    let mut pairs: Vec<(u32, u8)> = Vec::with_capacity(BLOCK);
    for b in 0..blocks {
        pairs.clear();
        pairs.extend((b * BLOCK..((b + 1) * BLOCK).min(docs.len())).map(|d| (tfs[d], norm_ids[docs[d] as usize])));
        fronts.push(Impacts::front(&mut pairs));
    }
    let impacts = fronts.iter().skip(1).fold(fronts[0], |a, b| a.union(b));
    let mut out = Vec::new();
    // Headers, then the blocks' impacts (padded to 4), then the data.
    out.resize(if headers { blocks * BLOCK_HEADER } else { 0 }, 0);
    let mut impact_at = Vec::with_capacity(blocks);
    if headers {
        for f in &fronts {
            impact_at.push(out.len() as u32);
            f.write(&mut out);
        }
        out.resize(out.len().next_multiple_of(4), 0);
    }
    let mut prev: i64 = -1;
    let mut gaps = [0u32; BLOCK];
    let mut freqs = [0u32; BLOCK];
    for b in 0..blocks {
        let range = b * BLOCK..((b + 1) * BLOCK).min(docs.len());
        let n = range.len();
        for (i, d) in range.clone().enumerate() {
            gaps[i] = (docs[d] as i64 - prev - 1) as u32;
            prev = docs[d] as i64;
            freqs[i] = tfs[d] - 1;
        }
        let rel = out.len() as u32;
        let (mut gw, mut fw) = (0, 0);
        if n == BLOCK {
            (gw, fw) = (bitpack::width(&gaps), bitpack::width(&freqs));
            bitpack::pack(&gaps, gw, &mut out);
            bitpack::pack(&freqs, fw, &mut out);
        } else {
            for &g in &gaps[..n] {
                put_varint(&mut out, g as u64);
            }
            for &f in &freqs[..n] {
                put_varint(&mut out, f as u64);
            }
        }
        if headers {
            let h = b * BLOCK_HEADER;
            out[h..h + 4].copy_from_slice(&docs[range.end - 1].to_le_bytes());
            out[h + 4..h + 8].copy_from_slice(&rel.to_le_bytes());
            out[h + 8] = gw;
            out[h + 9] = fw;
            out[h + 10] = (n - 1) as u8;
            out[h + 11] = fronts[b].n;
            out[h + 12..h + 16].copy_from_slice(&impact_at[b].to_le_bytes());
        }
    }
    Encoded { bytes: out, df: docs.len() as u32, last: *docs.last().unwrap(), impacts, aligned: headers }
}

fn tmp_for(path: &Path) -> std::path::PathBuf {
    path.with_extension("tmp")
}

/// What a segment's vectors of one field are built for: the namespace's generation of
/// centroids for the field (the segment that carries it, `Index::generation`), how many vectors
/// of the field the namespace holds, and how they're compared.
#[derive(Clone, Copy)]
pub struct VectorTarget<'a> {
    pub generation: Option<&'a Segment>,
    pub total: usize,
    pub metric: vector::Metric,
}

/// Writes passages indexed in memory as a segment: `chunks` in order (their passages numbered
/// one after the other). Terms are encoded in parallel. Passages' stored text goes into a new
/// blob file of id `blob_id` (next to the segment), written first.
pub fn write_chunks(path: &Path, chunks: &[&MemIndex], blob_id: u64, generation: Option<&Segment>, total: usize) -> std::io::Result<()> {
    write_chunks_with(path, chunks, blob_id, &[VectorTarget { generation, total, metric: vector::Metric::Cosine }])
}

/// `write_chunks`, for vector fields built for `targets` (by field; vectors stored as each
/// field's metric stores them).
pub fn write_chunks_with(path: &Path, chunks: &[&MemIndex], blob_id: u64, targets: &[VectorTarget<'_>]) -> std::io::Result<()> {
    crate::faults::check("segment write")?;
    let fields = chunks.first().map_or(0, |c| c.fields);
    let mut offsets = Vec::with_capacity(chunks.len());
    let mut columns = Columns::new(fields);
    for c in chunks {
        for (name, column) in &c.attrs {
            if !columns.attrs.iter().any(|(n, _)| n == name) {
                columns.attrs.push((name.clone(), Column::new(column.kind())));
            }
        }
    }
    for c in chunks {
        for (name, column) in &mut columns.attrs {
            let mine = c.attrs.iter().find(|(n, _)| n == name).map(|(_, col)| col);
            for d in 0..c.len() {
                column.push(mine.and_then(|col| col.get(d)).as_ref());
            }
        }
        offsets.push(columns.keys.len() as u32);
        let base = columns.keys.len();
        for (f, list) in c.vectors.iter().enumerate().filter(|(_, l)| !l.is_empty()) {
            if columns.vectors.len() <= f {
                columns.vectors.resize_with(f + 1, Vec::new);
            }
            columns.vectors[f].resize(base, None);
            columns.vectors[f].extend(list.iter().map(|v| v.as_deref().map(vector::VectorRef::F16)));
        }
        columns.stored.resize(columns.stored.len() + c.len(), None);
        columns.keys.extend_from_slice(&c.keys);
        columns.versions.extend_from_slice(&c.versions);
        columns.passages.extend_from_slice(&c.passages);
        for f in 0..fields {
            columns.lengths[f].extend(c.lengths[f].iter().map(|&n| n.min(u16::MAX as u32) as u16));
        }
    }
    let norm_ids = columns.norm_ids();
    // Stored text, posting lists and the vector index at once: none needs another.
    let text = || -> std::io::Result<Vec<(usize, TextRef)>> {
        let stored: Vec<(usize, &[String])> = chunks.iter().flat_map(|c| &c.texts).enumerate().filter_map(|(d, t)| t.as_deref().map(|t| (d, t))).collect();
        if stored.is_empty() {
            return Ok(Vec::new());
        }
        let refs = blob::write(path.parent().unwrap_or(Path::new(".")), blob_id, &stored.iter().map(|(_, t)| *t).collect::<Vec<_>>())?;
        Ok(stored.iter().map(|(d, _)| *d).zip(refs).collect())
    };
    let postings = || {
        let mut keys: Vec<&[u8]> = chunks.iter().flat_map(|c| c.postings.keys().map(|k| &k[..])).collect();
        keys.par_sort_unstable();
        keys.dedup();
        let lists: Vec<Encoded> = keys
            .par_iter()
            .map(|key| {
                let (mut docs, mut tfs) = (Vec::new(), Vec::new());
                for (c, &base) in chunks.iter().zip(&offsets) {
                    if let Some(p) = c.postings.get(*key) {
                        docs.extend(p.docs.iter().map(|d| d + base));
                        tfs.extend_from_slice(&p.tfs);
                    }
                }
                encode(&docs, &tfs, &norm_ids[key[0] as usize])
            })
            .collect();
        (keys, lists)
    };
    // Field by field, one after another: each field's build in memory only while it's built.
    let vectors = || -> Vec<Option<vector::Built>> {
        (0..columns.vectors.len())
            .map(|f| {
                let target = targets.get(f).copied().unwrap_or(VectorTarget { generation: None, total: 0, metric: vector::Metric::Cosine });
                let generation = target.generation.filter(|g| g.vector_metric(f) == Some(target.metric)).and_then(|g| g.vector_generation(f));
                build_vectors(&columns.vectors[f], blob_id, generation, None, target.total, target.metric)
            })
            .collect()
    };
    let ((refs, (keys, lists)), built) = rayon::join(|| rayon::join(text, postings), vectors);
    for (d, r) in refs? {
        columns.stored[d] = Some(r);
    }
    let tmp = tmp_for(path);
    let mut writer = Writer::create(&tmp)?;
    for (key, list) in keys.iter().zip(&lists) {
        writer.add(key, list)?;
    }
    writer.finish(&tmp, path, fields, &columns, &norm_ids, built)
}

/// The vector index of a segment's documents (`vectors` per document), if any have vectors.
/// The vector index of a segment being written as `id`: into `generation` (the namespace's, if
/// it has one), copying what `known` holds, or its own (see `vector::build`).
fn build_vectors(vectors: &[Option<vector::VectorRef<'_>>], id: u64, generation: Option<vector::Generation<'_>>, known: Option<vector::Known<'_>>, total: usize, metric: vector::Metric) -> Option<vector::Built> {
    let with: Vec<(u32, vector::VectorRef)> = vectors.iter().enumerate().filter_map(|(d, v)| v.map(|v| (d as u32, v))).collect();
    let dims = with.first()?.1.len();
    // (A generation of other dimensions isn't built into, `vector::builds_into`: a namespace has
    // one dimension; this is for a file that isn't what it should be.)
    Some(vector::build(&with, dims, 0x5EED_F0F0 ^ dims as u64, id, generation, known, total, metric))
}

/// Builds a segment of `count` documents from text (`text(doc, field)`), on every core: documents
/// are indexed in chunks, then written as one segment. Keys are the document numbers.
pub fn build<'t>(path: &Path, fields: usize, count: usize, text: &(dyn Fn(usize, usize) -> &'t str + Sync)) -> std::io::Result<()> {
    assert!(fields <= MAX_FIELDS && count < u32::MAX as usize);
    let chunks = (rayon::current_num_threads() * 4).max(1);
    let per = count.div_ceil(chunks).max(1);
    let built: Vec<MemIndex> = (0..chunks)
        .into_par_iter()
        .map(|c| {
            let mut m = MemIndex::new(fields);
            let mut texts: Vec<&str> = Vec::with_capacity(fields);
            for doc in c * per..((c + 1) * per).min(count) {
                texts.clear();
                texts.extend((0..fields).map(|f| text(doc, f)));
                m.add(doc as u64, 0, 0, &texts);
            }
            m
        })
        .collect();
    write_chunks(path, &built.iter().collect::<Vec<_>>(), 0, None, 0)
}

/// Merges segments into one, leaving out their deleted passages: posting lists are decoded,
/// renumbered and re-encoded term by term (never all in memory), lengths recomputed from the
/// exact ones kept per passage. Stored text stays where it is (the references are copied) unless
/// its blob file is in `rewrite`, in which case the stored text goes
/// into a new blob file of id `blob_id`. Returns the passages kept.
///
/// Each vector field is built for its `targets` entry (by field): into the generation of
/// centroids there, copying the codes of inputs already in it. An input without vectors of a
/// field adds none of it; a result with vectors of the first field alone is version 8 or 9.
pub fn merge(path: &Path, inputs: &[(&Segment, &Bitmap)], rewrite: &std::collections::HashSet<u64>, blob_id: u64, targets: &[VectorTarget<'_>]) -> std::io::Result<usize> {
    crate::faults::check("merge write")?;
    let fields = inputs.iter().map(|(s, _)| s.fields).max().unwrap_or(0);
    let mut columns = Columns::new(fields);
    for (seg, _) in inputs {
        for (name, kind) in seg.attr_columns() {
            if !columns.attrs.iter().any(|(n, _)| *n == name) {
                columns.attrs.push((name, Column::new(kind)));
            }
        }
    }
    let dir = path.parent().unwrap_or(Path::new("."));
    let mut out_blob: Option<blob::Writer> = None;
    // Each field's vectors in the inputs are of one metric, which the result's are of too:
    // vectors stored for one (normalized, or not) mean something else under another.
    let nfields = inputs.iter().map(|(s, _)| s.vector_fields()).max().unwrap_or(0);
    let mut metrics: Vec<vector::Metric> = Vec::with_capacity(nfields);
    for f in 0..nfields {
        let mut of = inputs.iter().filter_map(|(s, _)| s.vector_metric(f));
        let metric = targets.get(f).map(|t| t.metric).or_else(|| of.clone().next()).unwrap_or_default();
        if let Some(other) = of.find(|m| *m != metric) {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, format!("segments whose vectors are compared by {} and by {} can't be merged", metric.name(), other.name())));
        }
        metrics.push(metric);
    }
    let present: Vec<bool> = (0..nfields).map(|f| inputs.iter().any(|(s, _)| s.vector_count(f) > 0)).collect();
    columns.vectors = present.iter().map(|_| Vec::new()).collect();
    // Old document → new, per input (u32::MAX: deleted).
    let mut remap: Vec<Vec<u32>> = Vec::with_capacity(inputs.len());
    for (seg, deleted) in inputs {
        let mut m = Vec::with_capacity(seg.docs as usize);
        for d in 0..seg.docs {
            if deleted.get(d) {
                m.push(u32::MAX);
                continue;
            }
            m.push(columns.keys.len() as u32);
            columns.keys.push(seg.key(d));
            columns.versions.push(seg.version(d));
            columns.passages.push(seg.passage(d));
            for f in 0..fields {
                columns.lengths[f].push(seg.length(d, f));
            }
            let values = seg.attributes(d);
            for (name, column) in &mut columns.attrs {
                column.push(values.iter().find(|(n, _)| n == name).map(|(_, v)| v));
            }
            for (f, list) in columns.vectors.iter_mut().enumerate() {
                if present[f] {
                    list.push(seg.vector_ref(f, d));
                }
            }
            let moved = match seg.text_ref(d) {
                Some(r) if !rewrite.contains(&r.blob) => {
                    columns.stored.push(Some(r));
                    continue;
                }
                _ => seg.stored(d),
            };
            columns.stored.push(match moved {
                Some(texts) => {
                    if out_blob.is_none() {
                        out_blob = Some(blob::Writer::create(dir, blob_id)?);
                    }
                    Some(out_blob.as_mut().unwrap().add(&texts.iter().map(String::as_str).collect::<Vec<_>>())?)
                }
                None => None,
            });
        }
        remap.push(m);
    }
    if let Some(w) = out_blob {
        w.finish()?;
    }
    let norm_ids = columns.norm_ids();
    let tmp = tmp_for(path);
    let mut writer = Writer::create(&tmp)?;
    let mut iters: Vec<_> = inputs.iter().map(|(s, _)| s.entries()).collect();
    let mut current: Vec<Option<TermInfo>> = iters.iter_mut().map(|it| it.next_entry()).collect();
    let (mut docs, mut tfs) = (Vec::new(), Vec::new());
    let mut key = Vec::with_capacity(48);
    // The vector index meanwhile, field by field: what a field's inputs already hold of the
    // generation it merges into (if the result doesn't outgrow it), its lists, codes and factors
    // by new document, copied instead of worked out, in memory only while that field is built.
    let vectors = || -> Vec<Option<vector::Built>> {
        (0..nfields)
            .map(|f| {
                if !present[f] {
                    return None;
                }
                let metric = metrics[f];
                let target = targets.get(f).copied().unwrap_or(VectorTarget { generation: None, total: 0, metric });
                let generation = target.generation.filter(|g| g.vector_metric(f) == Some(metric)).and_then(|g| g.vector_generation(f));
                let vectors: usize = inputs.iter().map(|(s, d)| s.vector_count(f).saturating_sub(d.count())).sum();
                let dims = inputs.iter().find_map(|(s, _)| s.vector_dims(f)).unwrap_or(0);
                let reuse = generation.filter(|g| vector::builds_into(Some(g), dims, vectors, target.total));
                let (mut lists, mut codes, mut pre, mut along): (Vec<u32>, Vec<u64>, Vec<vector::Pre>, Vec<f32>) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
                if let Some(g) = reuse {
                    let words = g.padded / 64;
                    for (seg, deleted) in inputs {
                        let same = seg.vector_generation(f).is_some_and(|mine| mine.id == g.id && mine.padded == g.padded && mine.centroids.len() == g.centroids.len());
                        for d in (0..seg.docs).filter(|&d| !deleted.get(d)) {
                            let at = codes.len();
                            codes.resize(at + words, 0);
                            let coded = if same { seg.vector_coded(f, d, &mut codes[at..]) } else { None };
                            lists.push(coded.map_or(u32::MAX, |c| c.0));
                            pre.push(coded.map_or(vector::Pre::default(), |c| c.1));
                            if metric == vector::Metric::Dot {
                                along.push(coded.map_or(0.0, |c| c.2));
                            }
                        }
                    }
                }
                build_vectors(&columns.vectors[f], blob_id, generation, reuse.map(|_| vector::Known { lists: &lists, codes: &codes, pre: &pre, along: &along }), target.total, metric)
            })
            .collect()
    };
    let (postings, built) = rayon::join(|| -> std::io::Result<()> { loop {
        // The smallest key any input is at.
        let Some(first) = (0..inputs.len()).filter(|&i| current[i].is_some()).min_by(|&a, &b| iters[a].key.cmp(&iters[b].key)) else { break };
        key.clear();
        key.extend_from_slice(&iters[first].key);
        docs.clear();
        tfs.clear();
        for i in 0..inputs.len() {
            let Some(info) = current[i] else { continue };
            if iters[i].key != key {
                continue;
            }
            let (d, t) = inputs[i].0.read_list(info);
            for (doc, tf) in d.into_iter().zip(t) {
                let new = remap[i][doc as usize];
                if new != u32::MAX {
                    docs.push(new);
                    tfs.push(tf);
                }
            }
            current[i] = iters[i].next_entry();
        }
        if !docs.is_empty() {
            writer.add(&key, &encode(&docs, &tfs, &norm_ids[key[0] as usize]))?;
        }
    }
    Ok(()) }, vectors);
    postings?;
    let kept = columns.keys.len();
    writer.finish(&tmp, path, fields, &columns, &norm_ids, built)?;
    Ok(kept)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attrs::Filter;

    /// Columns of every width, with a step, the integers' extremes, sorted values (zones wholly
    /// inside or outside a condition), a column where every document has the same value, and
    /// strings by the thousand: what was written comes back, and every condition checked on a
    /// column's codes matches the documents it matches one document at a time.
    #[test]
    fn columns_of_every_shape_agree_with_rows() {
        let dir = std::env::temp_dir().join(format!("hinny-columns-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut rng = 0x9E37_79B9_7F4A_7C15u64;
        let mut next = move || {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            rng
        };
        let docs = 5000u64;
        let mut m = MemIndex::new(1);
        let mut written: Vec<Vec<(String, Value)>> = Vec::new();
        for d in 0..docs {
            let r = next();
            let mut attrs = vec![("constant".to_string(), Value::Int(7)), ("one".to_string(), Value::Str("same".into()))];
            // A byte a code, with documents that have none.
            if d % 3 != 0 {
                attrs.push(("small".to_string(), Value::Int((r % 200) as i64 - 20)));
            }
            // Sorted, in steps of 60: two bytes a code, and zones a range takes whole or not at all.
            attrs.push(("sorted".to_string(), Value::Int(1_700_000_000 + d as i64 * 60)));
            attrs.push(("wide".to_string(), Value::Int((r % 3_000_000_000) as i64 - 1_500_000_000)));
            attrs.push(("huge".to_string(), Value::Int([NO_INT + 1, i64::MAX, 0, -1, r as i64][(r >> 40) as usize % 5].max(NO_INT + 1))));
            // An empty string is no value.
            attrs.push(("kind".to_string(), Value::Str(["pdf", "Mail", "jpg", "", "PDF"][(r >> 20) as usize % 5].into())));
            attrs.push(("path".to_string(), Value::Str(format!("/home/user{}/Doc{d}.txt", d % 40))));
            // Tags: one half the documents have (kept as a bit a document), ones a few have (as
            // their numbers), documents with several and with none; a column where every
            // document has the one tag, and one where none has any.
            let mut tags: Vec<String> = Vec::new();
            if d % 2 == 0 {
                tags.push("common".into());
            }
            if d % 5 == 0 {
                tags.push(format!("t{}", d % 700));
            }
            if (r >> 12) % 7 == 0 {
                tags.push("Mixed".into());
            }
            if (r >> 30) % 11 == 0 {
                tags.push("Über".into());
            }
            tags.sort();
            attrs.push(("tags".to_string(), Value::Tags(tags)));
            attrs.push(("all".to_string(), Value::Tags(vec!["every".into()])));
            attrs.push(("empty".to_string(), Value::Tags(Vec::new())));
            m.add_full(d, 1, 0, &["x"], &attrs, &[]);
            written.push(attrs.into_iter().filter(|(_, v)| *v != Value::Str(String::new()) && *v != Value::Tags(Vec::new())).collect());
        }
        let path = dir.join("seg");
        write_chunks(&path, &[&m], 0, None, 0).unwrap();
        let seg = Segment::open(&path).unwrap();
        for d in (0..docs).step_by(37).chain([docs - 1]) {
            let (mut got, mut want) = (seg.attributes(d as u32), written[d as usize].clone());
            got.sort_by(|a, b| a.0.cmp(&b.0));
            want.sort_by(|a, b| a.0.cmp(&b.0));
            assert_eq!(got, want, "document {d}");
        }
        let widths: Vec<(String, usize)> = seg.attrs.iter().zip(&seg.layouts).map(|((n, _, _), l)| (n.clone(), l.unwrap().width)).collect();
        let width = |name: &str| widths.iter().find(|(n, _)| n == name).unwrap().1;
        assert_eq!([width("constant"), width("one"), width("small"), width("sorted"), width("wide"), width("huge"), width("kind"), width("path")], [0, 0, 1, 2, 4, 8, 1, 2]);

        let n = |s: &str| s.to_string();
        let int = |x: i64| Value::Int(x);
        let text = |s: &str| Value::Str(s.into());
        let mut filters = vec![
            Filter::Eq(n("constant"), int(7)),
            Filter::Eq(n("constant"), int(8)),
            Filter::Range(n("constant"), Some(8), None),
            Filter::Exists(n("constant")),
            Filter::Eq(n("one"), text("same")),
            Filter::Eq(n("one"), text("other")),
            Filter::Prefix(n("one"), n("SA")),
            Filter::Exists(n("small")),
            Filter::Range(n("small"), Some(-20), Some(179)),
            Filter::Range(n("small"), Some(-21), Some(-21)),
            Filter::Range(n("small"), Some(180), None),
            Filter::In(n("small"), vec![int(-20), int(0), int(179), int(500), text("pdf")]),
            // Between two steps, exactly on one, and the ends.
            Filter::Eq(n("sorted"), int(1_700_000_000 + 60 * 2000)),
            Filter::Eq(n("sorted"), int(1_700_000_000 + 60 * 2000 + 1)),
            Filter::Range(n("sorted"), Some(1_700_000_000 + 60 * 1000 + 1), Some(1_700_000_000 + 60 * 3100 - 1)),
            Filter::Range(n("sorted"), Some(1_700_000_000 + 59), Some(1_700_000_000 + 59)),
            Filter::Range(n("sorted"), None, Some(1_700_000_000)),
            Filter::Range(n("sorted"), Some(1_700_000_000 + 60 * 4999), None),
            Filter::Range(n("sorted"), Some(i64::MIN + 5), Some(i64::MAX - 5)),
            Filter::Range(n("wide"), Some(-10_000_000), Some(250_000_000)),
            Filter::Range(n("wide"), Some(5), Some(4)),
            Filter::Eq(n("huge"), int(i64::MAX)),
            Filter::Eq(n("huge"), int(NO_INT + 1)),
            Filter::Range(n("huge"), Some(-1), Some(0)),
            Filter::Range(n("huge"), None, Some(-2)),
            Filter::Range(n("huge"), Some(1), None),
            Filter::Exists(n("kind")),
            Filter::Eq(n("kind"), text("pdf")),
            Filter::Eq(n("kind"), text("")),
            Filter::Eq(n("kind"), int(3)),
            Filter::In(n("kind"), vec![text("jpg"), text("PDF"), text("none"), int(1)]),
            Filter::In(n("kind"), vec![]),
            // Without case: two strings that aren't next to each other in the dictionary.
            Filter::Prefix(n("kind"), n("pd")),
            Filter::Contains(n("kind"), n("A")),
            Filter::Contains(n("kind"), n("zzz")),
            Filter::Prefix(n("kind"), n("")),
            Filter::Eq(n("path"), text("/home/user7/Doc47.txt")),
            Filter::Eq(n("path"), text("/home/user7/Doc48.txt")),
            Filter::Prefix(n("path"), n("/home/user3")),
            Filter::Prefix(n("path"), n("/HOME/User39/")),
            Filter::Contains(n("path"), n("doc49")),
            Filter::In(n("path"), vec![text("/home/user0/Doc0.txt"), text("/home/user39/Doc4999.txt"), text("/nowhere")]),
            Filter::Exists(n("nothing")),
            Filter::Eq(n("nothing"), text("x")),
            Filter::Not(Box::new(Filter::Prefix(n("path"), n("/home/user1")))),
            Filter::And(vec![Filter::Eq(n("kind"), text("Mail")), Filter::Range(n("sorted"), Some(1_700_000_000 + 60 * 1024), Some(1_700_000_000 + 60 * 2047)), Filter::Not(Box::new(Filter::Exists(n("small"))))]),
            Filter::Or(vec![Filter::Eq(n("kind"), text("jpg")), Filter::Range(n("small"), Some(100), None), Filter::Contains(n("path"), n("user12/"))]),
            Filter::Eq(n("tags"), text("common")),
            Filter::Eq(n("tags"), text("COMMON")),
            Filter::Eq(n("tags"), text("t35")),
            Filter::Eq(n("tags"), text("t36")),
            Filter::Eq(n("tags"), int(1)),
            Filter::Eq(n("tags"), Value::Tags(vec!["common".into()])),
            Filter::In(n("tags"), vec![text("t0"), text("t695"), text("Mixed"), text("none"), int(3)]),
            Filter::In(n("tags"), vec![]),
            Filter::Exists(n("tags")),
            Filter::Not(Box::new(Filter::Exists(n("tags")))),
            Filter::Not(Box::new(Filter::Eq(n("tags"), text("common")))),
            Filter::Prefix(n("tags"), n("T1")),
            Filter::Prefix(n("tags"), n("ü")),
            Filter::Prefix(n("tags"), n("")),
            Filter::Contains(n("tags"), n("OMM")),
            Filter::Contains(n("tags"), n("")),
            Filter::Contains(n("tags"), n("zzz")),
            Filter::Range(n("tags"), Some(0), Some(10)),
            Filter::And(vec![Filter::Eq(n("tags"), text("common")), Filter::Eq(n("tags"), text("Mixed")), Filter::Not(Box::new(Filter::Eq(n("tags"), text("Über"))))]),
            Filter::Or(vec![Filter::Eq(n("tags"), text("t5")), Filter::Eq(n("kind"), text("pdf"))]),
            Filter::Glob(n("path"), n("/home/user7/*"), false),
            Filter::Glob(n("path"), n("/home/user?/Doc4?.txt"), false),
            Filter::Glob(n("path"), n("*/doc49.TXT"), true),
            Filter::Glob(n("path"), n("*/doc49.TXT"), false),
            Filter::Glob(n("path"), n("*"), false),
            Filter::Glob(n("path"), n("/home/user1*/Doc*7.txt"), false),
            Filter::Glob(n("kind"), n("?df"), true),
            Filter::Glob(n("kind"), n("pdf"), false),
            Filter::Glob(n("kind"), n(""), false),
            Filter::Glob(n("tags"), n("t?"), false),
            Filter::Glob(n("tags"), n("*ber"), false),
            Filter::Glob(n("tags"), n("ü*"), true),
            Filter::Glob(n("tags"), n("t1*5"), false),
            Filter::Not(Box::new(Filter::Glob(n("tags"), n("*"), false))),
            Filter::Glob(n("nothing"), n("*"), false),
            Filter::Glob(n("small"), n("*"), false),
            Filter::Eq(n("all"), text("every")),
            Filter::Eq(n("all"), text("none")),
            Filter::Exists(n("all")),
            Filter::Prefix(n("all"), n("EV")),
            Filter::Exists(n("empty")),
            Filter::Eq(n("empty"), text("every")),
            Filter::Not(Box::new(Filter::Contains(n("empty"), n("")))),
        ];
        for t in (0..700).step_by(9) {
            filters.push(Filter::Eq(n("tags"), text(&format!("t{t}"))));
            filters.push(Filter::Prefix(n("tags"), format!("t{}", t % 70)));
        }
        // And a few hundred made up: ranges and values around what the columns hold.
        for _ in 0..300 {
            let r = next();
            let (a, b) = ((r % 400) as i64 - 60, ((r >> 16) % 400) as i64 - 60);
            filters.push(match r >> 60 & 3 {
                0 => Filter::Range(n("small"), Some(a.min(b)), Some(a.max(b))),
                1 => Filter::Range(n("sorted"), Some(1_700_000_000 + a * 733), Some(1_700_000_000 + b * 1777)),
                2 => Filter::Range(n("wide"), Some(a * 7_000_000), Some(b * 9_000_000)),
                _ => Filter::Eq(n("path"), text(&format!("/home/user{}/Doc{}.txt", (r >> 8) % 41, (r >> 24) % 5100))),
            });
        }
        for f in &filters {
            let b = f.bind(&seg.attr_columns());
            let got = seg.matching(&b);
            let want: Vec<u32> = (0..seg.docs).filter(|&d| b.matches(&seg.row(d))).collect();
            assert_eq!(got.count(), want.len(), "{f:?}");
            assert_eq!(got.ones().collect::<Vec<_>>(), want, "{f:?}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Prefixes and parts without case, on a dictionary: the same documents as lowercasing every
    /// document's string, with capitals, letters outside ASCII, and the two characters outside
    /// ASCII whose lowercase is inside it (İ and the Kelvin sign), in a column that has them and
    /// in one that doesn't.
    #[test]
    fn strings_without_case_agree_with_rows() {
        let dir = std::env::temp_dir().join(format!("hinny-case-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut rng = 0xD1B5_4A32_D192_ED03u64;
        let mut next = move || {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            rng
        };
        let plain = ["report", "Report", "REPORT", "rep", "kelvin", "Kiosk", "invoice", "Index", "is", "IS", "müller", "MÜLLER", "Ärger", "straße", "ΣΟΦΟΣ", "σοφός", "a.b", "A_B", "@home", "`home", "ix", "I", "k", "K"];
        let odd = ["\u{130}stanbul", "\u{130}", "x\u{130}", "\u{212A}elvin", "0\u{212A}", "\u{212A}", "i\u{307}stanbul", "D\u{130}K\u{130}"];
        let mut m = MemIndex::new(1);
        for d in 0..3000u64 {
            let word = |all: bool, r: u64| {
                let r = r as usize;
                if all && r % 5 == 0 { odd[(r >> 8) % odd.len()] } else { plain[(r >> 8) % plain.len()] }
            };
            // One to three words, some run together.
            let join = ["", " ", "/"][(next() % 3) as usize];
            let ascii_and_more = [word(false, next()), word(false, next()), word(false, next())][..1 + (next() % 3) as usize].join(join);
            let with_odd = [word(true, next()), word(true, next()), word(true, next())][..1 + (next() % 3) as usize].join(join);
            let mut attrs = vec![("usual".to_string(), Value::Str(ascii_and_more)), ("odd".to_string(), Value::Str(with_odd))];
            if d % 7 == 0 {
                attrs.pop();
            }
            m.add_full(d, 1, 0, &["x"], &attrs, &[]);
        }
        let path = dir.join("seg");
        write_chunks(&path, &[&m], 0, None, 0).unwrap();
        let seg = Segment::open(&path).unwrap();
        let flags: Vec<(String, bool)> = seg.attrs.iter().zip(&seg.layouts).map(|((n, _, _), l)| (n.clone(), l.unwrap().into_ascii)).collect();
        assert!(flags.contains(&("usual".to_string(), false)) && flags.contains(&("odd".to_string(), true)), "{flags:?}");

        // Conditions cut out of the strings there are, as written and lowercased, and a few that
        // match nothing or everything.
        let mut parts: Vec<String> = ["", "i", "I", "k", "K", "is", "ki", "ik", "i\u{307}", "\u{130}", "\u{212A}", "ς", "σ", "Σ", "ss", "ß", "nothing", "t r", "t/r", "@", "`", "."].iter().map(|s| s.to_string()).collect();
        for word in plain.iter().chain(&odd) {
            for form in [word.to_string(), word.to_lowercase()] {
                let at: Vec<usize> = form.char_indices().map(|(i, _)| i).chain([form.len()]).collect();
                for (i, &a) in at.iter().enumerate() {
                    for &b in &at[i + 1..] {
                        parts.push(form[a..b].to_string());
                    }
                }
            }
        }
        parts.sort_unstable();
        parts.dedup();
        let mut some = 0;
        for column in ["usual", "odd"] {
            for part in &parts {
                for f in [Filter::Prefix(column.to_string(), part.clone()), Filter::Contains(column.to_string(), part.clone())] {
                    let b = f.bind(&seg.attr_columns());
                    let got = seg.matching(&b);
                    let want: Vec<u32> = (0..seg.docs).filter(|&d| b.matches(&seg.row(d))).collect();
                    some += !want.is_empty() as usize;
                    assert_eq!(got.ones().collect::<Vec<_>>(), want, "{f:?}");
                }
            }
        }
        assert!(some > 400, "{some} conditions matched something, of {}", parts.len() * 4);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn matching_agrees_with_rows() {
        let dir = std::env::temp_dir().join(format!("hinny-matching-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut m = MemIndex::new(1);
        for d in 0..1000u64 {
            let mut attrs = vec![("kind".to_string(), Value::Str(["pdf", "Mail", "jpg"][d as usize % 3].into()))];
            // Missing in some documents, negative in others.
            if d % 7 != 0 {
                attrs.push(("n".to_string(), Value::Int(d as i64 % 50 - 10)));
            }
            m.add_full(d, 1, 0, &["x"], &attrs, &[]);
        }
        let path = dir.join("seg");
        write_chunks(&path, &[&m], 0, None, 0).unwrap();
        let seg = Segment::open(&path).unwrap();
        let n = |s: &str| s.to_string();
        let filters = [
            Filter::Eq(n("n"), Value::Int(3)),
            Filter::Eq(n("n"), Value::Int(NO_INT)),
            Filter::Range(n("n"), Some(-5), Some(20)),
            Filter::Range(n("n"), None, Some(0)),
            Filter::Exists(n("n")),
            Filter::Exists(n("nothing")),
            Filter::In(n("n"), vec![Value::Int(1), Value::Int(30)]),
            Filter::Eq(n("kind"), Value::Str("Mail".into())),
            Filter::Prefix(n("kind"), "p".into()),
            Filter::Not(Box::new(Filter::Range(n("n"), Some(0), None))),
            Filter::And(vec![Filter::Range(n("n"), Some(0), None), Filter::Or(vec![Filter::Eq(n("kind"), Value::Str("pdf".into())), Filter::Not(Box::new(Filter::Exists(n("n"))))])]),
            Filter::And(vec![]),
            Filter::Or(vec![]),
        ];
        for f in &filters {
            let b = f.bind(&seg.attr_columns());
            let got = seg.matching(&b);
            let want: Vec<u32> = (0..seg.docs).filter(|&d| b.matches(&seg.row(d))).collect();
            assert_eq!(got.ones().collect::<Vec<_>>(), want, "{f:?}");
            assert_eq!(got.count(), want.len(), "{f:?}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn unit_vectors(n: usize, dims: usize) -> Vec<Vec<u16>> {
        let mut s = 0x9E37_79B9_7F4A_7C15u64;
        let mut rnd = move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s % 20_001) as f32 / 10_000.0 - 1.0
        };
        let topics: Vec<Vec<f32>> = (0..60).map(|_| (0..dims).map(|_| rnd()).collect()).collect();
        (0..n)
            .map(|i| {
                let mut v: Vec<f32> = topics[i % 60].iter().map(|t| t + 0.6 * rnd()).collect();
                assert!(vector::normalize(&mut v));
                vector::to_f16(&v)
            })
            .collect()
    }

    /// Writes a segment of these vectors alone, in lists as they were built.
    fn write_built(path: &Path, vectors: &[Vec<u16>], built: vector::Built) -> Segment {
        let n = vectors.len();
        let columns = Columns {
            keys: (0..n as u64).collect(),
            versions: vec![1; n],
            passages: vec![0; n],
            lengths: vec![vec![0; n]],
            attrs: Vec::new(),
            vectors: vec![vectors.iter().map(|v| Some(vector::VectorRef::F16(v))).collect()],
            stored: vec![None; n],
        };
        let tmp = tmp_for(path);
        Writer::create(&tmp).unwrap().finish(&tmp, path, 1, &columns, &columns.norm_ids(), vec![Some(built)]).unwrap();
        let s = Segment::open(path).unwrap();
        s.verify().unwrap();
        s
    }

    fn refs(vectors: &[Vec<u16>]) -> Vec<(u32, vector::VectorRef<'_>)> {
        vectors.iter().enumerate().map(|(d, v)| (d as u32, vector::VectorRef::F16(v))).collect()
    }

    fn version_of(path: &Path) -> u32 {
        u32_at(&std::fs::read(path).unwrap(), 4)
    }

    /// The ten nearest of `q`, and those a comparison with every vector finds.
    fn found(s: &Segment, q: &[f32]) -> (Vec<u64>, Vec<u64>) {
        let view = s.vector_view(0).unwrap();
        let (mut top, mut exact) = (vector::Nearest::new(10), vector::Nearest::new(10));
        view.search_rotated_by(q, &view.rotation.apply(q), Segment::router([s].into_iter(), 0), 0, &|_| true, None, &mut top, 0, 1.0, &crate::stop::Stop::NEVER, &|id| id);
        (0..s.docs).for_each(|d| exact.offer(s.vector_key(0, d, q).unwrap(), d as u64));
        let ids = |top: vector::Nearest| top.into_sorted().into_iter().map(|(_, id)| id).collect();
        (ids(top), ids(exact))
    }

    /// More lists than 16 bits count are written and read back, and searched by groups.
    #[test]
    fn a_segment_of_seventy_thousand_lists() {
        let path = std::env::temp_dir().join(format!("hinny-lists-{}.swt", std::process::id()));
        let (dims, lists) = (64, 70_000);
        let vectors = unit_vectors(3000, dims);
        let rotation = vector::Rotation::new(dims, 9);
        // Centroids by the vectors, each with many more or less like it.
        let mut centroids = Vec::with_capacity(lists * dims);
        let mut s = 5u64;
        for i in 0..lists {
            for x in rotation.apply_ref(vector::VectorRef::F16(&vectors[i % 3000])) {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                centroids.push(x + (s % 2001) as f32 / 20_000.0 - 0.05);
            }
        }
        let generation = vector::Generation { id: 1, trained_on: 3000, nprobe: 512, budgets: vector::Budgets::default(), padded: dims, centroids: &centroids };
        let built = vector::build(&refs(&vectors), dims, 9, 2, Some(generation), None, 3000, vector::Metric::Cosine);
        assert!(built.docs.len() == 3000 && built.offsets.len() == lists + 1);
        let past = built.offsets.windows(2).skip(65_536).filter(|w| w[1] > w[0]).count();
        assert!(past > 50, "{past} lists past 65,536 that hold something");
        let s = write_built(&path, &vectors, built);
        assert_eq!(s.vector_generation(0).unwrap().centroids.len(), lists * dims);
        assert_eq!(s.vector_cache_bytes(), 0);
        let mut code = vec![0u64; 1];
        let lists_of: Vec<u32> = (0..3000).map(|d| s.vector_coded(0, d, &mut code).unwrap().0).collect();
        assert!(lists_of.iter().any(|&l| l > 65_536));
        let mut hits = 0;
        for d in (0..3000).step_by(60) {
            let (got, want) = found(&s, &vector::VectorRef::F16(&vectors[d]).to_f32());
            assert_eq!(got[0], d as u64);
            hits += got.iter().filter(|id| want.contains(id)).count();
        }
        assert!(s.vector_cache_bytes() > 0, "the groups of its centroids");
        assert!(hits >= 450, "{hits} of 500 found");
        drop(s);
        std::fs::remove_file(&path).unwrap();
    }

    /// Vectors are coded in a multiple of 64 dimensions, and the segment is then of version 11; a
    /// generation from before that is built into, and merged, in the width and the version it has.
    #[test]
    fn a_generation_keeps_the_width_it_was_trained_in() {
        let dir = std::env::temp_dir().join(format!("hinny-widths-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let dims = 384;
        let vectors = unit_vectors(5000, dims);
        let memory = |range: std::ops::Range<usize>| {
            let mut m = MemIndex::new(1);
            for d in range {
                m.add_full(d as u64, 1, 0, &[""], &[], &[(0, vector::VectorRef::F16(&vectors[d]).to_f32().into_owned())]);
            }
            m
        };
        for (padded, version) in [(512, COSINE_VERSION), (384, VERSION)] {
            let at = |name: &str| dir.join(format!("{name}-{padded}.swt"));
            let built = vector::build_wide(&refs(&vectors), dims, padded, 0x5EED_F0F0 ^ dims as u64, 1, None, None, 5000, vector::Metric::Cosine);
            assert!(built.generation == 1 && built.codes.len() == 5000 * padded / 64);
            let first = write_built(&at("first"), &vectors, built);
            assert_eq!(version_of(&at("first")), version);
            // A flush goes into the generation, whichever width it has.
            let extra = memory(0..300);
            write_chunks(&at("second"), &[&extra], 2, Some(&first), 5300).unwrap();
            let second = Segment::open(&at("second")).unwrap();
            assert_eq!((version_of(&at("second")), second.vector_generation(0).map(|g| (g.id, g.padded))), (version, Some((1, padded))));
            // And so does a merge, with the codes it finds copied.
            let none = |s: &Segment| Bitmap::new(s.docs as usize);
            merge(&at("merged"), &[(&first, &none(&first)), (&second, &none(&second))], &Default::default(), 3, &[VectorTarget { generation: Some(&first), total: 5300, metric: vector::Metric::Cosine }]).unwrap();
            let merged = Segment::open(&at("merged")).unwrap();
            assert_eq!((version_of(&at("merged")), merged.vector_generation(0).map(|g| (g.id, g.padded))), (version, Some((1, padded))));
            let (mut a, mut b) = (vec![0u64; padded / 64], vec![0u64; padded / 64]);
            for d in (0..5000).step_by(7) {
                let (want, got) = (first.vector_coded(0, d, &mut a).unwrap(), merged.vector_coded(0, d, &mut b).unwrap());
                assert!(want.0 == got.0 && a == b, "document {d}");
            }
            let mut hits = 0;
            for d in (0..5000).step_by(100) {
                let (got, want) = found(&merged, &vector::VectorRef::F16(&vectors[d]).to_f32());
                hits += got.iter().filter(|id| want.contains(id)).count();
            }
            assert!(hits >= 490, "{padded} wide: {hits} of 500 found");
        }
        // Trained by a write that has no generation: the narrow width.
        write_chunks(&dir.join("new.swt"), &[&memory(0..5000)], 4, None, 5000).unwrap();
        assert_eq!((version_of(&dir.join("new.swt")), Segment::open(&dir.join("new.swt")).unwrap().vector_generation(0).map(|g| g.padded)), (VERSION, Some(384)));
        // A width that isn't a power of two can't be in a segment of an earlier version.
        let path = dir.join("new.swt");
        let mut bytes = std::fs::read(&path).unwrap();
        bytes[4..8].copy_from_slice(&FIELDS_VERSION.to_le_bytes());
        let sum = crc32fast::hash(&bytes[..HEADER - 4]);
        bytes[HEADER - 4..HEADER].copy_from_slice(&sum.to_le_bytes());
        std::fs::write(&path, bytes).unwrap();
        assert!(Segment::open(&path).is_err_and(|e| e.to_string().contains("dimensions it can't have")));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
