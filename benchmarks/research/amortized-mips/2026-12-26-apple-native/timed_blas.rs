//! Maximum inner product search with 1-bit codes: what each part of Hinny's way of doing it is
//! worth, against the ways it is usually done, in one search loop over the same kernels.
//!
//!   cargo run --release -p hinny --example mips_ablation [-- OUT_DIR]
//!
//! 200,000 vectors of 256 dimensions in 1,000 topics, 1,000 queries like them, with lengths as
//! generated, spread over a factor of 10 or 100 vector by vector, or over 10 or 100 topic by
//! topic. Prints tables as it goes; with OUT_DIR, writes them there (`results.md`) with every
//! number behind them (`results.json`). N, QUERIES and ROUNDS in the environment make it smaller.
//!
//! **One loop.** Every variant is `Layout::search` below: centroids ranked, a list at a time
//! scanned as 1-bit codes 32 at once, candidates reranked by their exact product (rows in half
//! precision). What differs is data, and three switches (`Upgrades`). It is written as
//! `vector::search_lists` is, less filters and several segments; `check_against_library` checks that
//! with every upgrade on it is that search: the same results, codes scanned and vectors read, query by query.
//!
//! **Every encoding is one identity**, ⟨q, x⟩ = K + m·t + ⟨q − s, r⟩: r is what the code is of, t
//! is an exact number kept per vector, and K, m and s are the query's, per list:
//! - orthogonal (Hinny): x = λc + r with r ⊥ c. t = λ, m = ⟨q, c⟩, K = 0, s = the query's part
//!   along c.
//! - translated (as FAISS does inner product): r = x − c, s = c, K = ⟨q, c⟩, m = 1, t = ⟨c, x − c⟩.
//! - translated, at its best: r = x − μ for the mean μ of the list's own vectors, and the
//!   query's multiple of μ taken off that leaves the least of it: s = βμ, K = ⟨q, μ⟩, m = β,
//!   t = ⟨μ, x − μ⟩.
//!
//! Timing is of one thread, with everything in memory and read once before. Every variant is
//! timed in turn, ROUNDS times over; a query's time is the median of its rounds, and p50 and p99
//! are over queries. Counts (recall, codes, reranks, misses) don't depend on the machine.

use std::cell::OnceCell;
use std::fmt::Write as _;
use std::ops::Range;
use std::sync::Arc;
use std::time::Instant;

use hinny::Metric;
use hinny::bitmap::Bitmap;
use hinny::mips_bounds::{self, Across, Approach, Clustering, Lists, MAX_AXES, Summaries, WORTH_ASKING, Weighting};
use hinny::stop::Stop;
use hinny::vector::{self, Among, Blocked, Nearest, Pre, QueryCode, Rotation, Rows, Span, VectorRef, View};
use rayon::prelude::*;
use serde_json::{Value, json};

const DIMS: usize = 256;
const TOPICS: usize = 1000;
const K: usize = 30;
/// The recall variants are compared at.
const TARGET: f64 = 0.997;
/// The probes they are all compared at too.
const FIXED: [usize; 2] = [8, 32];
const SEED: u64 = 0x5EED_F0F0 ^ DIMS as u64;
/// How many candidates ahead rows are fetched, and the allowance for rounding: the library's.
const AHEAD: usize = 4;
const ROUNDING: f32 = 64.0 * f32::EPSILON;

// MARK: Data

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    /// In [0, 1).
    fn unit(&mut self) -> f32 {
        (self.next() % 1_000_000) as f32 / 1_000_000.0
    }
    fn normal(&mut self) -> f32 {
        (0..4).map(|_| self.unit()).sum::<f32>() - 2.0
    }
}

/// How the vectors' lengths are spread: by what factor, and whether topic by topic.
#[derive(Clone, Copy)]
struct Spread {
    name: &'static str,
    factor: f32,
    by_topic: bool,
    /// Items and users instead of topics (`recommended`).
    recommended: bool,
}

const SPREADS: [Spread; 6] = [
    Spread { name: "as generated", factor: 1.0, by_topic: false, recommended: false },
    Spread { name: "10× by vector", factor: 10.0, by_topic: false, recommended: false },
    Spread { name: "100× by vector", factor: 100.0, by_topic: false, recommended: false },
    Spread { name: "10× by topic", factor: 10.0, by_topic: true, recommended: false },
    Spread { name: "100× by topic", factor: 100.0, by_topic: true, recommended: false },
    Spread { name: "heavy-tailed, 1e-4 to 30, queries of another population", factor: 1.0, by_topic: false, recommended: true },
];

/// What matrix factorization makes of ratings, roughly: `n` items whose lengths go from 1e-4 (never
/// rated) to 30 (by everyone), most of them short, each a few of 40 genres in factors that matter less
/// and less, and the more popular the more of one direction all of them share; then `queries` users, who
/// hold that direction, a few genres and a taste of their own, and are none of them items.
/// (Synthetic: it has the shape and the lengths of such data, not its recall.)
fn recommended(n: usize, queries: usize) -> Vec<f32> {
    const GENRES: usize = 40;
    let mut rng = Rng(0x6A09_E667_F3BC_C909);
    let factor: Vec<f32> = (0..DIMS).map(|d| 1.0 / (1.0 + d as f32 / 8.0).sqrt()).collect();
    let of_factors = |rng: &mut Rng| -> Vec<f32> { unit_length(factor.iter().map(|f| f * rng.normal()).collect()) };
    let common = of_factors(&mut rng);
    let genres: Vec<Vec<f32>> = (0..GENRES).map(|_| of_factors(&mut rng)).collect();
    let mut out = Vec::with_capacity((n + queries) * DIMS);
    for i in 0..n + queries {
        let item = i < n;
        let popularity = rng.unit();
        let mut v = of_factors(&mut rng);
        let shared = if item { 0.2 + popularity } else { 0.8 };
        v.iter_mut().zip(&common).for_each(|(x, c)| *x += shared * c);
        for _ in 0..3 {
            let (genre, by) = (&genres[(rng.next() % GENRES as u64) as usize], 0.4 + 0.6 * rng.unit());
            v.iter_mut().zip(genre).for_each(|(x, g)| *x += by * g);
        }
        // 1e-4 to 30 evenly on a logarithmic scale would be as many of 30 as of 1e-4: the square
        // root makes the tail the long ones'.
        let length = if item { 1e-4 * 3e5f32.powf(1.0 - (1.0 - popularity).sqrt()) } else { 0.5 + rng.unit() };
        out.extend(unit_length(v).into_iter().map(|x| length * x));
    }
    out
}

fn unit_length(mut v: Vec<f32>) -> Vec<f32> {
    let length = vector::dot(&v, &v).sqrt();
    v.iter_mut().for_each(|x| *x /= length);
    v
}

/// `vector_bench`'s synthetic vectors: each a topic's centre and noise, then made 1/√factor to
/// √factor times as long (evenly on a logarithmic scale).
fn generate(n: usize, spread: Spread) -> Vec<f32> {
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let topics: Vec<Vec<f32>> = (0..TOPICS).map(|_| (0..DIMS).map(|_| rng.normal()).collect()).collect();
    let mut lengths = Rng(0x2545_F491_4F6C_DD1D);
    let of_topic: Vec<f32> = (0..TOPICS).map(|_| lengths.unit()).collect();
    let mut out = Vec::with_capacity(n * DIMS);
    for _ in 0..n {
        let topic = (rng.next() % TOPICS as u64) as usize;
        let place = if spread.by_topic { of_topic[topic] } else { lengths.unit() };
        let by = spread.factor.powf(place - 0.5);
        out.extend(topics[topic].iter().map(|c| by * (c + 0.8 * rng.normal())));
    }
    out
}

/// A distribution's vectors as every variant has them.
struct Data {
    n: usize,
    /// Rows in half precision, as segments keep them, and as f32 rotated.
    half: Vec<u16>,
    rotation: Rotation,
    rotated: Vec<f32>,
    queries: Vec<Vec<f32>>,
    queries_rotated: Vec<Vec<f32>>,
    /// Each query's ten greatest products, by scoring every row.
    truth: Vec<Vec<u32>>,
}

impl Data {
    fn new(n: usize, queries: usize, spread: Spread) -> Data { Self::from_all(n, if spread.recommended { recommended(n, queries) } else { generate(n + queries, spread) }) }
    fn from_all(n: usize, all: Vec<f32>) -> Data {
        let half: Vec<u16> = vector::to_f16(&all[..n * DIMS]);
        let rotation = Rotation::new(DIMS, SEED);
        let rotated = half.par_chunks(DIMS).flat_map_iter(|h| rotation.apply_ref(VectorRef::F16(h))).collect();
        let queries: Vec<Vec<f32>> = all[n * DIMS..].chunks(DIMS).map(<[f32]>::to_vec).collect();
        let queries_rotated = queries.iter().map(|q| rotation.apply(q)).collect();
        let truth = queries
            .par_iter()
            .map(|q| {
                let mut top = Nearest::new(K);
                (0..n).for_each(|i| top.offer(-Rows::F16(&half).dot(q, i, DIMS), i as u64));
                top.into_sorted().into_iter().map(|(_, id)| id as u32).collect()
            })
            .collect();
        Data { n, half, rotation, rotated, queries, queries_rotated, truth }
    }

    fn rows(&self) -> Vec<(u32, VectorRef<'_>)> {
        self.half.chunks_exact(DIMS).enumerate().map(|(i, h)| (i as u32, VectorRef::F16(h))).collect()
    }

    fn rotated(&self, doc: usize) -> &[f32] {
        let p = self.rotation.padded;
        &self.rotated[doc * p..(doc + 1) * p]
    }

    /// Every vector with the coordinate that makes them all equally long (so that the nearest to
    /// (q, 0) is the one of the greatest product with q).
    fn lifted(&self) -> Vec<f32> {
        let rows: Vec<Vec<f32>> = self.half.par_chunks(DIMS).map(|h| VectorRef::F16(h).to_f32().into_owned()).collect();
        let squares: Vec<f32> = rows.iter().map(|r| vector::dot(r, r)).collect();
        let longest = squares.iter().copied().fold(0.0, f32::max);
        rows.iter().zip(&squares).flat_map(|(r, s)| r.iter().copied().chain([(longest - s).max(0.0).sqrt()])).collect()
    }
}

// MARK: Variants

#[derive(Clone, Copy, PartialEq)]
enum Encoding {
    Orthogonal,
    Translated,
    TranslatedBest,
}

/// The order lists are probed in.
#[derive(Clone, Copy, PartialEq)]
enum Route {
    /// How near the query's direction, times the longest vector in the list (Hinny).
    Promise,
    /// ⟨q, c⟩, the greatest first.
    Product,
    /// The centroid's distance from the query (among lifted vectors).
    Distance,
    /// One of the library's, worked out from ⟨q, c⟩ (`Upgrades::fused`).
    Library(mips_bounds::Route),
}

#[derive(Clone, Copy, Default, PartialEq)]
struct Upgrades {
    /// Lists bounded by the least and the greatest λ in them, and by ‖q‖ times the longest.
    lists: bool,
    /// Codes bounded by the product's own bound, not a distance's.
    direct: bool,
    /// Blocks of 32 passed over by their spans.
    blocks: bool,
    /// Lists ordered, bounded and skipped by the one product ⟨q, c⟩ each, before anything else of
    /// them is read, and the search done when none that are left can hold a result.
    fused: bool,
    /// Lists and blocks bounded by the directions the list's rests lie along.
    axes: bool,
}

const NONE: Upgrades = Upgrades { lists: false, direct: false, blocks: false, fused: false, axes: false };
const ALL: Upgrades = Upgrades { lists: true, direct: true, blocks: true, fused: false, axes: false };
const FUSED: Upgrades = Upgrades { fused: true, ..ALL };
/// What the library does.
const LIBRARY: Upgrades = Upgrades { axes: true, ..FUSED };

/// Vectors in lists, coded, as a search reads them.
struct Layout {
    encoding: Encoding,
    route: Route,
    p: usize,
    centroids: Vec<f32>,
    /// What the codes are relative to: the centroids, or for `TranslatedBest` the lists' means.
    anchors: Vec<f32>,
    offsets: Vec<u32>,
    docs: Vec<u32>,
    blocked: Blocked,
    pre: Vec<Pre>,
    term: Vec<f32>,
    longest: Vec<f32>,
    list_spans: Vec<Span>,
    block_spans: Vec<Span>,
    /// (Orthogonal, in the library's order: none otherwise.)
    summaries: Summaries,
    /// Rows in half precision, in the codes' order.
    full: Vec<u16>,
}

/// What a search did.
#[derive(Default)]
struct Trace {
    /// The lists it reached within its budget, scanned or skipped.
    reached: Vec<u32>,
    lists_skipped: usize,
    /// Those it scanned codes of, and whether it was done before its budget was.
    lists_scanned: usize,
    stopped: bool,
}

impl Layout {
    /// `docs` of each list as the library's `built` has them, coded by `encoding` against its
    /// centroids. `space`: a document's rotated vector in the space the codes are of.
    fn new<'a>(data: &Data, built: &vector::Built, space: &(dyn Fn(usize) -> &'a [f32] + Sync), encoding: Encoding, route: Route, by_term: bool) -> Layout {
        let lists = built.radius.len();
        let p = built.centroids.len() / lists;
        let words = p / 64;
        let list = |c: usize| &built.docs[built.offsets[c] as usize..built.offsets[c + 1] as usize];
        let anchors: Vec<f32> = match encoding {
            Encoding::Orthogonal | Encoding::Translated => built.centroids.clone(),
            Encoding::TranslatedBest => (0..lists)
                .into_par_iter()
                .flat_map_iter(|c| {
                    let mut sum = vec![0f64; p];
                    list(c).iter().for_each(|&d| sum.iter_mut().zip(space(d as usize)).for_each(|(s, &x)| *s += x as f64));
                    sum.into_iter().map(move |s| (s / list(c).len().max(1) as f64) as f32)
                })
                .collect(),
        };
        // Per list: (term, document, factors, code) in the order they are kept.
        let coded: Vec<Vec<(f32, u32, Pre, Vec<u64>)>> = (0..lists)
            .into_par_iter()
            .map(|c| {
                let anchor = &anchors[c * p..(c + 1) * p];
                let square = vector::dot(anchor, anchor);
                let mut coded: Vec<(f32, u32, Pre, Vec<u64>)> = list(c)
                    .iter()
                    .map(|&d| {
                        let x = space(d as usize);
                        let mut code = vec![0u64; words];
                        let (term, factors) = match encoding {
                            Encoding::Orthogonal => {
                                let along = if square > 0.0 { vector::dot(x, anchor) / square } else { 0.0 };
                                let part: Vec<f32> = anchor.iter().map(|a| along * a).collect();
                                (along, vector::encode(x, &part, &mut code))
                            }
                            Encoding::Translated | Encoding::TranslatedBest => (vector::dot(x, anchor) - square, vector::encode(x, anchor, &mut code)),
                        };
                        (term, d, Pre::of(factors, &code), code)
                    })
                    .collect();
                coded.sort_by(|a, b| if by_term { b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)) } else { a.1.cmp(&b.1) });
                coded
            })
            .collect();
        let longest = coded.iter().map(|l| l.iter().map(|v| vector::dot(space(v.1 as usize), space(v.1 as usize)).sqrt()).fold(0.0, f32::max)).collect();
        let coded: Vec<_> = coded.into_iter().flatten().collect();
        let codes: Vec<u64> = coded.iter().flat_map(|v| v.3.iter().copied()).collect();
        let (term, pre): (Vec<f32>, Vec<Pre>) = coded.iter().map(|v| (v.0, v.2)).unzip();
        let docs: Vec<u32> = coded.iter().map(|v| v.1).collect();
        let (list_spans, block_spans) = Span::all(&term, &pre, &built.offsets);
        Layout {
            encoding,
            route,
            p,
            centroids: built.centroids.clone(),
            anchors,
            offsets: built.offsets.clone(),
            blocked: Blocked::new(&codes, &built.offsets, words),
            full: docs.iter().flat_map(|&d| data.half[d as usize * DIMS..(d as usize + 1) * DIMS].iter().copied()).collect(),
            docs,
            pre,
            term,
            longest,
            list_spans,
            block_spans,
            summaries: Summaries::default(),
        }
    }

    /// With up to `axes` axes a list, and probed in the order of `route`.
    fn with_axes(mut self, data: &Data, axes: usize, route: mips_bounds::Route) -> Layout {
        let lists = Lists { centroids: &self.centroids, padded: self.p, offsets: &self.offsets, along: &self.term, rest: &|j| self.pre[j].norm, rotated: &|j| data.rotated(self.docs[j] as usize).to_vec() };
        self.summaries = Summaries::build(&lists, axes);
        self.route = Route::Library(route);
        self
    }

    /// Bytes a vector a search keeps besides its row: what `with` needs, every array counted.
    fn bytes(&self, with: Upgrades) -> f64 {
        let f32s = |n: usize| n * 4;
        let mut bytes = self.blocked.bytes.len() + f32s(self.blocked.starts.len() + self.offsets.len() + self.docs.len() + self.term.len() + self.centroids.len()) + self.pre.len() * size_of::<Pre>();
        // Each list's longest vector and radius.
        bytes += f32s(2 * self.longest.len());
        if self.encoding == Encoding::TranslatedBest {
            bytes += f32s(self.anchors.len());
        }
        if with.lists {
            bytes += size_of_val(&self.list_spans[..]);
        }
        if with.blocks {
            bytes += size_of_val(&self.block_spans[..]);
        }
        if with.axes {
            bytes += self.summaries.bytes();
        } else if with.fused {
            bytes += f32s(self.summaries.centroid_sq.len());
        }
        bytes as f64 / self.docs.len() as f64
    }

    /// The search (the module's comment): `q` for the rows, `qr` rotated for the codes.
    fn search(&self, q: &[f32], qr: &[f32], nprobe: usize, with: Upgrades, top: &mut Nearest, mut trace: Option<&mut Trace>) {
        let p = self.p;
        let lists = self.longest.len();
        let qq = vector::dot(qr, qr);
        let length = qq.sqrt();
        let centroid = |c: usize| &self.centroids[c * p..(c + 1) * p];
        // (The library's routes and bounds, of one product a list.)
        let mut approaches: Vec<Approach> = Vec::new();
        let mut uppers: Vec<f32> = Vec::new();
        if with.fused {
            for c in 0..lists {
                let a = Approach::new(vector::dot(qr, centroid(c)), self.summaries.centroid_sq[c], qq);
                let lengths = self.longest[c] * length;
                approaches.push(a);
                uppers.push(if self.offsets[c] == self.offsets[c + 1] { f32::NEG_INFINITY } else { (lengths.min(self.list_spans[c].most(a.product, a.across)) + ROUNDING * lengths).next_up() });
            }
        }
        let mut onwards: Vec<f32> = Vec::new();
        let mut order: Vec<(f32, usize)> = match self.route {
            Route::Library(route) => (0..lists).map(|c| (route.key(&approaches[c], self.list_spans[c], self.longest[c], uppers[c], length, p), c)).collect(),
            Route::Promise => {
                let unit: Vec<f32> = qr.iter().map(|x| x / length).collect();
                (0..lists).map(|c| (-self.longest[c] * (1.0 - vector::dist2(&unit, centroid(c)) / 2.0), c)).collect()
            }
            Route::Product => (0..lists).map(|c| (-vector::dot(qr, centroid(c)), c)).collect(),
            Route::Distance => (0..lists).map(|c| (vector::dist2(qr, centroid(c)), c)).collect(),
        };
        if let Some(priority) = PRIORITY.with(|v| v.borrow().clone()) {
            let blend=BLEND.with(|v|v.get());
            if blend<1.0 {
                order.sort_by(|a,b|b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
                let mut start=0;while start<lists {let mut end=start+1;while end<lists && order[end].0==order[start].0 {end+=1;}
                    let r=(start+1+end) as f32*0.5/lists as f32;for (value,c) in &mut order[start..end] {*value=-(blend*priority[*c]+(1.-blend)*r);}start=end;}
            } else {for (value, c) in &mut order { *value = -priority[*c]; }}
        }
        let nearer = |a: &(f32, usize), b: &(f32, usize)| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1));
        let mut sorted = 0;
        let mut candidates: Vec<(f32, f32, u32)> = Vec::new();
        let mut qc: Option<QueryCode> = None;
        let mut weighted = [0u32; 32];
        let mut part = vec![0f32; p];
        let mut beside = Across::new(p);
        let rows = Rows::F16(&self.full);
        for probed in 0..lists {
            if probed == sorted {
                let stretch = (2 * nprobe.min(lists)).max(32).max(sorted).min(lists - sorted);
                if stretch < lists - sorted {
                    order[sorted..].select_nth_unstable_by(stretch - 1, nearer);
                }
                order[sorted..sorted + stretch].sort_unstable_by(nearer);
                if with.fused {
                    let mut most = order[sorted + stretch..].iter().fold(f32::NEG_INFINITY, |most, o| most.max(uppers[o.1]));
                    onwards.resize(sorted + stretch, most);
                    for at in (sorted..sorted + stretch).rev() {
                        most = most.max(uppers[order[at].1]);
                        onwards[at] = most;
                    }
                }
                sorted += stretch;
            }
            if probed >= nprobe && top.len() >= top.k {
                break;
            }
            if with.fused && -onwards[probed] > top.threshold() {
                if let Some(t) = &mut trace {
                    t.stopped = true;
                }
                break;
            }
            let c = order[probed].1;
            let (start, n) = (self.offsets[c] as usize, (self.offsets[c + 1] - self.offsets[c]) as usize);
            if let Some(t) = &mut trace {
                t.reached.push(c as u32);
            }
            if with.fused && -uppers[c] > top.threshold() {
                if let Some(t) = &mut trace {
                    t.lists_skipped += 1;
                }
                continue;
            }
            // The list's terms: ⟨q, x⟩ = `constant` + `times` · term + ⟨q − part, r⟩.
            let anchor = &self.anchors[c * p..(c + 1) * p];
            let (square, product) = match approaches.get(c) {
                Some(a) => (a.centroid_sq, a.product),
                None => (vector::dot(anchor, anchor), vector::dot(qr, anchor)),
            };
            let share = if square > 0.0 { product / square } else { 0.0 };
            let (constant, times, taken) = match self.encoding {
                Encoding::Orthogonal => (0.0, product, share),
                Encoding::Translated => (product, 1.0, 1.0),
                Encoding::TranslatedBest => (product, share, share),
            };
            part.iter_mut().zip(anchor).for_each(|(x, &a)| *x = taken * a);
            let across = vector::dist2(qr, &part).sqrt();
            let lengths = self.longest[c] * length;
            let reaches = |top: &Nearest, most: f32| -(most + ROUNDING * lengths) <= top.threshold();
            if n == 0 {
                continue;
            }
            let mut most = None;
            let mut skip = if with.lists || self.encoding != Encoding::Orthogonal {
                !reaches(top, lengths.min(constant + self.list_spans[c].most(times, across)))
            } else {
                // As it was: the longest vector's length along the centroid, whatever its sign.
                let reach = if square > 0.0 { product.abs() / square.sqrt() } else { 0.0 };
                let across = (qq - share * product).max(0.0).sqrt();
                top.len() >= top.k && -(self.longest[c] * reach + across * self.list_spans[c].radius) > top.threshold()
            };
            let hopeful = self.summaries.as_ref().at_best(c, across).is_some_and(|rest| with.axes && !reaches(top, self.list_spans[c].along(product) + rest));
            let left = || self.block_spans[self.blocked.starts[c] as usize..self.blocked.starts[c + 1] as usize].iter().filter(|s| reaches(top, s.most(product, across))).take(WORTH_ASKING).count();
            if !skip && hopeful && left() >= WORTH_ASKING {
                beside.set(qr, &part);
                most = beside.most(&self.summaries.as_ref(), c, |rest| !reaches(top, self.list_spans[c].along(product) + rest));
                skip = most.is_some_and(|m| !reaches(top, self.list_spans[c].along(product) + m.of(self.list_spans[c].radius)));
            }
            if let Some(t) = &mut trace {
                t.lists_skipped += skip as usize;
                t.lists_scanned += !skip as usize;
            }
            if skip {
                continue;
            }
            candidates.clear();
            // (Fused: not before there is a block to score.)
            let mut tables = false;
            let set = |qc: &mut Option<QueryCode>| match qc {
                Some(qc) => qc.set(qr, &part),
                None => *qc = Some(QueryCode::new(qr, &part)),
            };
            if !with.fused {
                set(&mut qc);
                tables = true;
            }
            for (b, block) in (self.blocked.starts[c] as usize..self.blocked.starts[c + 1] as usize).enumerate() {
                let j = start + b * 32;
                let end = (j + 32).min(start + n);
                let span = &self.block_spans[block];
                if with.blocks && !reaches(top, constant + span.along(times) + most.map_or(f32::INFINITY, |m| m.of(span.radius)).min(across * span.radius)) {
                    continue;
                }
                if !tables {
                    set(&mut qc);
                    tables = true;
                }
                let Some(qc) = &qc else { break };
                qc.weighted_block(&self.blocked.bytes[block * self.blocked.block..(block + 1) * self.blocked.block], &mut weighted);
                top.estimated += end - j;
                let (pre, term) = (&self.pre[j..end], &self.term[j..end]);
                if with.direct {
                    let rounding = ROUNDING * lengths;
                    let least = (-top.threshold() - rounding - constant).next_down();
                    qc.below_along(&weighted, pre, term, times, least, u32::MAX, |i, est, most| candidates.push((-(constant + est), -(constant + most + rounding), (j + i) as u32)));
                } else {
                    let own = qc.norm * qc.norm;
                    qc.below_along_by_distance(&weighted, pre, term, 2.0 * times, (2.0 * (top.threshold() + constant) + own).next_up(), u32::MAX, |i, est, low| {
                        let off = pre[i].norm * pre[i].norm + term[i] * 2.0 * times + own + 2.0 * constant;
                        candidates.push(((est - off) / 2.0, (low - off) / 2.0, (j + i) as u32))
                    });
                }
            }
            candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
            let fetch = |i: usize, threshold: f32| {
                if let Some(&(_, _, j)) = candidates.get(i).filter(|c| c.1 < threshold) {
                    rows.prefetch(j as usize, DIMS);
                }
            };
            (0..AHEAD.min(candidates.len())).for_each(|i| fetch(i, top.threshold()));
            for (i, &(_, low, j)) in candidates.iter().enumerate() {
                fetch(i + AHEAD, top.threshold());
                if low > top.threshold() {
                    continue;
                }
                top.reranked += 1;
                top.offer(-rows.dot(q, j as usize, DIMS), self.docs[j as usize] as u64);
            }
        }
    }
}

// MARK: Measuring

/// What a search of every query found and did.
#[derive(Clone, Copy, Default)]
struct Counts {
    recall: f64,
    /// True neighbours missed a query: in lists the search didn't reach, and in lists it reached
    /// (a bound was wrong: of the list, its block or its code).
    probe_misses: f64,
    bound_misses: f64,
    scanned: f64,
    reranked: f64,
    lists_reached: f64,
    lists_skipped: f64,
    lists_scanned: f64,
    /// The share of queries that were done before their budget was.
    stopped: f64,
}

struct Variant<'a> {
    name: String,
    layout: &'a Layout,
    /// The queries as this layout's codes are searched with them.
    queries: &'a [Vec<f32>],
    with: Upgrades,
    /// Where each document is.
    list_of: Vec<u32>,
}

impl<'a> Variant<'a> {
    fn new(name: &str, layout: &'a Layout, queries: &'a [Vec<f32>], with: Upgrades) -> Variant<'a> {
        let mut list_of = vec![0; layout.docs.len()];
        for c in 0..layout.longest.len() {
            layout.docs[layout.offsets[c] as usize..layout.offsets[c + 1] as usize].iter().for_each(|&d| list_of[d as usize] = c as u32);
        }
        Variant { name: name.to_string(), layout, queries, with, list_of }
    }

    fn count(&self, data: &Data, nprobe: usize) -> Counts {
        self.count_of(data, nprobe, 0..data.queries.len())
    }

    /// Of some of the queries.
    fn count_of(&self, data: &Data, nprobe: usize, queries: Range<usize>) -> Counts {
        let m = queries.len() as f64;
        let each: Vec<[usize; 9]> = data.queries[queries.clone()]
            .par_iter()
            .zip(&self.queries[queries.clone()])
            .zip(&data.truth[queries])
            .map(|((q, qr), want)| {
                let (mut top, mut trace) = (Nearest::new(K), Trace::default());
                self.layout.search(q, qr, nprobe, self.with, &mut top, Some(&mut trace));
                let (estimated, reranked) = (top.estimated, top.reranked);
                let got: Vec<u32> = top.into_sorted().into_iter().map(|(_, id)| id as u32).collect();
                let missed: Vec<u32> = want.iter().copied().filter(|d| !got.contains(d)).collect();
                let reached = missed.iter().filter(|&&d| trace.reached.contains(&self.list_of[d as usize])).count();
                [want.len() - missed.len(), missed.len() - reached, reached, estimated, reranked, trace.lists_skipped, trace.lists_scanned, trace.reached.len(), trace.stopped as usize]
            })
            .collect();
        let mean = |i: usize| each.iter().map(|e| e[i]).sum::<usize>() as f64 / m;
        Counts { recall: mean(0) / K as f64, probe_misses: mean(1), bound_misses: mean(2), scanned: mean(3) / data.n as f64, reranked: mean(4) / data.n as f64, lists_skipped: mean(5), lists_scanned: mean(6), lists_reached: mean(7), stopped: mean(8) }
    }

    /// The fewest probes that reach `TARGET`, or if none does, the fewest that reach as much as
    /// every list does.
    fn matched(&self, data: &Data) -> (usize, bool) {
        self.matched_of(data, 0..data.queries.len())
    }

    fn matched_of(&self, data: &Data, queries: Range<usize>) -> (usize, bool) {
        let lists = self.layout.longest.len();
        let recall = |nprobe: usize| self.count_of(data, nprobe, queries.clone()).recall;
        let most = recall(lists);
        let target = TARGET.min(most);
        // (Recall grows with the probes, but for a threshold that tightens otherwise now and
        // then: bisected, then walked down while fewer do.)
        let (mut low, mut high) = (1, lists);
        while low < high {
            let middle = (low + high) / 2;
            if recall(middle) >= target { high = middle } else { low = middle + 1 }
        }
        while high > 1 && recall(high - 1) >= target {
            high -= 1;
        }
        (high, most >= TARGET)
    }
}

/// A search of the query of a number, its result given to `black_box`.
type Run<'a> = Box<dyn Fn(usize) + 'a>;

/// Milliseconds per query, p50 and p99, of each of `runs` over queries 0 to `queries`: one
/// thread, everything in turn.
fn time(queries: usize, runs: &[Run<'_>], rounds: usize) -> Vec<(f64, f64)> {
    let mut times = vec![vec![Vec::with_capacity(rounds); queries]; runs.len()];
    for round in 0..rounds {
        // Each round starts somewhere else, so no variant is always the first.
        for at in 0..runs.len() {
            let r = (at + round * 7) % runs.len();
            (0..queries).step_by(4).for_each(&runs[r]);
            for (i, times) in times[r].iter_mut().enumerate() {
                let t = Instant::now();
                runs[r](i);
                times.push(t.elapsed().as_secs_f64() * 1000.0);
            }
        }
    }
    let median = |mut t: Vec<f64>| { t.sort_by(f64::total_cmp); t[t.len() / 2] };
    times
        .into_iter()
        .map(|each| {
            let mut each: Vec<f64> = each.into_iter().map(median).collect();
            each.sort_by(f64::total_cmp);
            (each[queries / 2], each[(queries * 99 / 100).min(queries - 1)])
        })
        .collect()
}

// MARK: The library's own search

/// The library's view of an orthogonal layout, as it has one of a segment's. `rows`: where each
/// document's row is (its code's place).
fn library<'a>(data: &'a Data, built: &'a vector::Built, layout: &'a Layout, rows: &'a [u32]) -> View<'a> {
    View {
        rotation: &data.rotation,
        centroids: &built.centroids,
        radius: &built.radius,
        offsets: &built.offsets,
        docs: &layout.docs,
        pre: &layout.pre,
        blocks: &layout.blocked.bytes,
        starts: &layout.blocked.starts,
        block: layout.blocked.block,
        rows,
        by_code: true,
        full: Rows::F16(&layout.full),
        nprobe: built.nprobe as usize,
        budgets: built.budgets,
        metric: Metric::Dot,
        along: &layout.term,
        longest: &layout.longest,
        list_spans: &layout.list_spans,
        block_spans: &layout.block_spans,
        summaries: layout.summaries.as_ref(),
    }
}

fn places(layout: &Layout) -> Vec<u32> {
    let mut rows = vec![0; layout.docs.len()];
    layout.docs.iter().enumerate().for_each(|(j, &d)| rows[d as usize] = j as u32);
    rows
}

/// That `upgraded` is what the library builds, and this file's search of it with every upgrade
/// the library's: for every query the same results, codes scanned and vectors read.
fn check_against_library(data: &Data, built: &vector::Built, upgraded: &Layout, view: &View<'_>, nprobe: usize) {
    assert_eq!((&built.docs, &built.along, &built.longest), (&upgraded.docs, &upgraded.term, &upgraded.longest), "the library's lists");
    assert_eq!((&built.list_spans, &built.block_spans), (&upgraded.list_spans, &upgraded.block_spans), "the library's spans");
    assert_eq!(built.summaries, upgraded.summaries, "the library's axes");
    assert_eq!(Blocked::new(&built.codes, &built.offsets, upgraded.p / 64).bytes, upgraded.blocked.bytes, "the library's codes");
    for (i, (q, qr)) in data.queries.iter().zip(&data.queries_rotated).enumerate() {
        let (mut theirs, mut mine) = (Nearest::new(K), Nearest::new(K));
        view.search_rotated(q, qr, 0, &|_| true, None, &mut theirs, nprobe, 1.0, &Stop::NEVER);
        upgraded.search(q, qr, nprobe, LIBRARY, &mut mine, None);
        assert_eq!((theirs.estimated, theirs.reranked), (mine.estimated, mine.reranked), "query {i}: what the library's search did and this one's");
        assert_eq!(theirs.into_sorted(), mine.into_sorted(), "query {i}: the library's results and this one's");
    }
}

// MARK: Filters

/// A filter that passes a share of the documents: neighbours by number (a range of dates, where
/// documents are numbered as they come), or scattered over all of them.
struct Passing {
    share: f64,
    neighbouring: bool,
    bits: OnceCell<Arc<Bitmap>>,
}

impl Passing {
    fn new(n: usize, share: f64, neighbouring: bool) -> Passing {
        let (from, len) = (n as u32 / 3, (n as f64 * share) as u32);
        let mut bits = Bitmap::new(n);
        for d in 0..n as u32 {
            let passes = if neighbouring { d >= from && d < from + len } else { (d as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32 < (share * (1u64 << 32) as f64) as u64 };
            if passes {
                bits.set(d);
            }
        }
        Passing { share, neighbouring, bits: OnceCell::from(Arc::new(bits)) }
    }

    /// The library's filtered search, at the budget it has measured for this share.
    fn search(&self, view: &View<'_>, q: &[f32], qr: &[f32]) -> Nearest {
        let mut top = Nearest::new(K);
        let bits = self.bits.get().expect("made with it");
        // (As the index does: lists are masked from the first on when up to a sixteenth passes.)
        let among = Among { bits: &self.bits, make: None, share: self.share, kept: self.share, mask: self.share <= 1.0 / 16.0 };
        view.search_rotated(q, qr, 0, &|d| bits.get(d), Some(among), &mut top, 0, self.share, &Stop::NEVER);
        top
    }
}

/// What the order within a list does to a filtered search: the library's, with lists in
/// documents' order and by λ.
fn filtered(data: &Data, orders: &[(&str, View<'_>)], rounds: usize, report: &mut Report) -> Vec<Value> {
    report.line("");
    report.line("Filtered, by the library's search at the budget it measured, with lists in documents' order and by λ (blocks are passed over by their spans in both; a filter that up to a sixteenth passes masks every block from the first on):");
    report.line("");
    report.line("| Passing | Order | Recall@10 | p50 ms | p99 ms | Passing codes scored | Reranked |");
    report.line("| :--- | :--- | ---: | ---: | ---: | ---: | ---: |");
    let filters: Vec<Passing> = [0.02, 0.05, 0.2].into_iter().flat_map(|share| [true, false].map(|near| Passing::new(data.n, share, near))).collect();
    let mut runs: Vec<Run<'_>> = Vec::new();
    for f in &filters {
        for (_, view) in orders {
            runs.push(Box::new(move |i| { std::hint::black_box(f.search(view, &data.queries[i], &data.queries_rotated[i]).into_sorted()); }));
        }
    }
    let times = time(data.queries.len(), &runs, rounds);
    let mut out = Vec::new();
    for (i, f) in filters.iter().enumerate() {
        let bits = f.bits.get().expect("made with it");
        let truth: Vec<Vec<u64>> = data
            .queries
            .par_iter()
            .map(|q| {
                let mut top = Nearest::new(K);
                bits.ones().for_each(|d| top.offer(-Rows::F16(&data.half).dot(q, d as usize, DIMS), d as u64));
                top.into_sorted().into_iter().map(|(_, id)| id).collect()
            })
            .collect();
        for (o, (order, view)) in orders.iter().enumerate() {
            let (mut found, mut scanned, mut reranked) = (0, 0, 0);
            for ((q, qr), want) in data.queries.iter().zip(&data.queries_rotated).zip(&truth) {
                let top = f.search(view, q, qr);
                (scanned, reranked) = (scanned + top.estimated, reranked + top.reranked);
                found += top.into_sorted().iter().filter(|(_, id)| want.contains(id)).count();
            }
            let m = data.queries.len();
            let (recall, scanned, reranked) = (found as f64 / (m * K) as f64, scanned as f64 / (m * data.n) as f64, reranked as f64 / (m * data.n) as f64);
            let (p50, p99) = times[i * orders.len() + o];
            let kind = if f.neighbouring { "neighbouring documents" } else { "scattered documents" };
            report.line(&format!("| {} of {kind} | {order} | {recall:.4} | {p50:.4} | {p99:.4} | {} | {:.3}% |", percent(f.share), percent(scanned), 100.0 * reranked));
            out.push(json!({ "share": f.share, "documents": kind, "order": order, "recall_at_10": recall, "p50_ms": p50, "p99_ms": p99, "codes_scanned_share": scanned, "reranked_share": reranked }));
        }
    }
    out
}

// MARK: The query's quantization

#[derive(Clone, Copy, PartialEq)]
enum Quantized {
    /// The query's part as it is.
    Exact,
    /// To 4 bits, each value to the nearest level (what Hinny does).
    Nearest,
    /// To 4 bits, each value up or down at random, so that it is right on average (RaBitQ's
    /// paper), independently for every dimension and list.
    Random,
}

/// A search of the first `nprobe` lists of an orthogonal layout by plain arithmetic, with the
/// query's part quantized one way or another and the bound at `epsilon`. Every other part of the
/// search is the same for all, so they are paired: the same queries, lists, codes and rows.
struct Paired {
    /// Pairs of the query and a vector in those lists whose bound is under their true product;
    /// the same of pairs with a true neighbour; and how many pairs there were of each.
    violations: usize,
    pairs: usize,
    neighbour_violations: usize,
    neighbour_pairs: usize,
    found: usize,
    reranked: usize,
    /// Σ (estimated − true share of the lengths)², over the pairs.
    squared_error: f64,
}

fn paired(data: &Data, layout: &Layout, codes: &[u64], at: usize, nprobe: usize, how: Quantized, epsilon: f32) -> Paired {
    let (q, qr, truth) = (&data.queries[at], &data.queries_rotated[at], &data.truth[at]);
    let p = layout.p;
    let words = p / 64;
    let mut rng = Rng(0xD1CE_0000_0000_0001 ^ (at as u64 + 1) << 20);
    let length = vector::dot(qr, qr).sqrt();
    let unit: Vec<f32> = qr.iter().map(|x| x / length).collect();
    let mut order: Vec<(f32, usize)> = (0..layout.longest.len()).map(|c| (-layout.longest[c] * (1.0 - vector::dist2(&unit, &layout.centroids[c * p..(c + 1) * p]) / 2.0), c)).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut top = Nearest::new(K);
    let mut out = Paired { violations: 0, pairs: 0, neighbour_violations: 0, neighbour_pairs: 0, found: 0, reranked: 0, squared_error: 0.0 };
    let scale = epsilon / ((p - 1) as f32).sqrt();
    for &(_, c) in order.iter().take(nprobe) {
        let centroid = &layout.centroids[c * p..(c + 1) * p];
        let product = vector::dot(qr, centroid);
        let times = product / vector::dot(centroid, centroid);
        let mut part: Vec<f32> = qr.iter().zip(centroid).map(|(x, c)| x - times * c).collect();
        let across = vector::dot(&part, &part).sqrt();
        let true_part = part.clone();
        part.iter_mut().for_each(|x| *x /= across);
        let (low, high) = part.iter().fold((f32::MAX, f32::MIN), |(l, h), &x| (l.min(x), h.max(x)));
        let delta = (high - low) / 15.0;
        match how {
            Quantized::Exact => {}
            Quantized::Nearest => part.iter_mut().for_each(|x| *x = low + delta * ((*x - low) / delta + 0.5).floor().min(15.0)),
            Quantized::Random => part.iter_mut().for_each(|x| *x = low + delta * ((*x - low) / delta + rng.unit()).floor().min(15.0)),
        }
        let sum: f32 = part.iter().sum();
        let mut candidates: Vec<(f32, f32, usize)> = Vec::new();
        for j in layout.offsets[c] as usize..layout.offsets[c + 1] as usize {
            let (pre, code) = (&layout.pre[j], &codes[j * words..(j + 1) * words]);
            let mut set = 0f32;
            for (w, &bits) in code.iter().enumerate() {
                let mut b = bits;
                while b != 0 {
                    set += part[w * 64 + b.trailing_zeros() as usize];
                    b &= b - 1;
                }
            }
            let est = (2.0 * set - sum) / (p as f32).sqrt() * pre.inv_ip;
            let most = (est + pre.err * scale).min(1.0);
            // The query's part is across the centroid, so its product with x is that with r.
            let doc = layout.docs[j];
            let lengths = across * pre.norm;
            let true_share = vector::dot(&true_part, data.rotated(doc as usize)) / lengths.max(1e-30);
            let violated = (most < true_share - 1e-5) as usize;
            out.pairs += 1;
            out.violations += violated;
            out.squared_error += (est - true_share).powi(2) as f64;
            if truth.contains(&doc) {
                out.neighbour_pairs += 1;
                out.neighbour_violations += violated;
            }
            let exact = layout.term[j] * product;
            candidates.push((-(exact + lengths * est), -(exact + lengths * most), j));
        }
        let before = top.threshold();
        candidates.retain(|c| c.1 <= before);
        candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, bound, j) in candidates {
            if bound <= top.threshold() {
                out.reranked += 1;
                top.offer(-Rows::F16(&layout.full).dot(q, j, DIMS), layout.docs[j] as u64);
            }
        }
    }
    out.found = top.into_sorted().iter().filter(|(_, id)| truth.contains(&(*id as u32))).count();
    out
}

// MARK: Reporting

fn percent(x: f64) -> String {
    format!("{:.2}%", 100.0 * x)
}

struct Report {
    markdown: String,
    json: Vec<Value>,
}

impl Report {
    fn line(&mut self, line: &str) {
        println!("{line}");
        self.markdown.push_str(line);
        self.markdown.push('\n');
    }
}

thread_local! { static PRIORITY: std::cell::RefCell<Option<Vec<f32>>> = std::cell::RefCell::new(None); }
fn floats(path:&std::path::Path) -> Vec<f32> {
    std::fs::read(path).unwrap().chunks_exact(4).map(|x| f32::from_le_bytes(x.try_into().unwrap())).collect()
}

thread_local! { static BLEND: std::cell::Cell<f32> = std::cell::Cell::new(1.0); }
struct FastSketch { k:usize,r:usize,scale:f32,steps:usize,blend:f32,means:Vec<f32>,axes:Vec<f32>,w:Vec<f32>,sd:Vec<f32>,floor:Vec<f32>,eig:Vec<f32>,avg:Vec<f32>,zl:Vec<f32>,zh:f32,inv_n:Vec<f32> }
#[inline] fn cdf(z:f32,table:&[f32])->f32 {
 let a=(z.abs()*128.).min(1023.9999); let i=a as usize;
 let v=table[i]+(table[i+1]-table[i])*(a-i as f32);
 if z>=0. {1.-v} else {v}
}
impl FastSketch {
 fn new(path:&std::path::Path,c:usize)->Self{
  let a=floats(path);let mut at=0;let mut take=|n:usize|{let v=a[at..at+n].to_vec();at+=n;v};
  let h=take(6);let k=h[0] as usize;let r=h[1] as usize;let scale=h[2];let steps=h[3] as usize;let blend=h[4];let zh=h[5];
  let means=take(c*k*200);let axes=take(c*r*200);let w=take(c*k);let sd=take(c*k);let floor=take(c);let eig=take(c*r);let avg=take(c);let zl=take(c*k);let inv_n=take(c);assert_eq!(at,a.len());
  Self{k,r,scale,steps,blend,means,axes,w,sd,floor,eig,avg,zl,zh,inv_n}
 }
 fn predict(&self,raw:&[f32],table:&[f32])->Vec<f32>{
  let norm=vector::dot(raw,raw).sqrt();let q:Vec<f32>=raw[..200].iter().map(|x|x/norm).collect();
  let k=self.k;let r=self.r;let c=self.avg.len();
  let mu:Vec<f32>=self.means.chunks_exact(200).map(|x|vector::dot(&q,x)).collect();
  let mut sd=Vec::with_capacity(c*k);let mut inv=Vec::with_capacity(c*k);
  for i in 0..c {
   let mut var=self.floor[i];
   for j in 0..r {let a=(i*r+j)*200;let z=vector::dot(&q,&self.axes[a..a+200]);var+=z*z*self.eig[i*r+j];}
   let f=(var/self.avg[i]).sqrt()*self.scale;
   for j in 0..k {let s=(self.sd[i*k+j]*f).max(0.005);sd.push(s);inv.push(s.recip());}
  }
  let (mut lo,mut hi)=(f32::NEG_INFINITY,f32::NEG_INFINITY);
  for j in 0..mu.len(){lo=lo.max(mu[j]+sd[j]*self.zl[j]);hi=hi.max(mu[j]+sd[j]*self.zh);}
  if !lo.is_finite() {lo=(0..mu.len()).map(|j|mu[j]-8.*sd[j]).fold(f32::INFINITY,f32::min);}
  for _ in 0..self.steps {
   let t=(lo+hi)*0.5;let mut cnt=0.;
   for j in 0..mu.len(){cnt+=self.w[j]*cdf((mu[j]-t)*inv[j],table);}
   if cnt>30. {lo=t;} else {hi=t;}
  }
  let t=(lo+hi)*0.5;
  let scores:Vec<f32>=if k==1 {(0..c).map(|i|(mu[i]-t)*inv[i]).collect()} else {(0..c).map(|i| (0..k).map(|j|{let a=i*k+j;self.w[a]*cdf((mu[a]-t)*inv[a],table)}).sum::<f32>()*self.inv_n[i]).collect()};
  let mut ix:Vec<usize>=(0..c).collect();ix.sort_by(|&i,&j|scores[i].total_cmp(&scores[j]).then(i.cmp(&j)));
  let mut rank=vec![0.;c];let mut start=0;while start<c {let mut end=start+1;while end<c && scores[ix[end]]==scores[ix[start]] {end+=1;}
   let val=(start+1+end) as f32*0.5/c as f32;for &i in &ix[start..end]{rank[i]=val;}start=end;}
  rank
 }
}


#[link(name="scipy_openblas-6cdc3b4a")]
unsafe extern "C" {
 fn scipy_cblas_sgemv(layout:i32,trans:i32,m:i32,n:i32,alpha:f32,a:*const f32,lda:i32,x:*const f32,incx:i32,beta:f32,y:*mut f32,incy:i32);
 fn scipy_openblas_set_num_threads(n:i32);
}
fn gemv(a:&[f32],x:&[f32],y:&mut [f32],beta:f32) {
 let m=y.len();let n=x.len();assert_eq!(a.len(),m*n);
 unsafe{scipy_cblas_sgemv(101,111,m as i32,n as i32,1.,a.as_ptr(),n as i32,x.as_ptr(),1,beta,y.as_mut_ptr(),1);}
}
impl Apple{
 fn predict_blas(&self,raw:&[f32])->Vec<f32>{
  let len=vector::dot(raw,raw).sqrt();let mut q:Vec<f32>=raw[..200].iter().map(|x|x/len).collect();
  let norm=vector::dot(&q,&q).sqrt();for x in &mut q{*x/=norm;}
  let mut z=self.b0.clone();gemv(&self.wx0,&q,&mut z,1.);for x in &mut z{*x=soft_leaky(*x);}
  for (i,l) in self.layers.iter().enumerate(){
   let last=i+1==self.layers.len();let mut next=l.bias.clone();gemv(&l.w,&z,&mut next,1.);gemv(&l.x,&q,&mut next,1.);
   for x in &mut next{*x=if last{norm*(*x)}else{soft_leaky(*x)};}z=next;
  }
  z
 }
}

struct AppleLayer { dim:usize, out:usize, w:Vec<f32>, x:Vec<f32>, bias:Vec<f32> }
struct Apple { wx0:Vec<f32>, b0:Vec<f32>, layers:Vec<AppleLayer> }
#[inline] fn soft_leaky(x:f32)->f32 {
 let u=50.*x;0.1*x+0.9*(u.max(0.)+(-u.abs()).exp().ln_1p())/50.
}
impl Apple {
 fn new(path:&std::path::Path)->Self{
  let a=floats(path);let mut at=0;let mut take=|n:usize|{let v=a[at..at+n].to_vec();at+=n;v};
  let h=take(3);let n=h[0] as usize;let out=h[1] as usize;assert_eq!(h[2] as usize,200);
  let wx0=take(out*200);let b0=take(out);let mut layers=Vec::new();let mut dim=out;
  for _ in 0..n {let h=take(2);let out=h[0] as usize;assert_eq!(dim,h[1] as usize);
   let w=take(out*dim);let x=take(out*200);let bias=take(out);layers.push(AppleLayer{dim,out,w,x,bias});dim=out;}
  assert_eq!(at,a.len());Self{wx0,b0,layers}
 }
 fn predict(&self,raw:&[f32])->Vec<f32>{
  let len=vector::dot(raw,raw).sqrt();let mut q:Vec<f32>=raw[..200].iter().map(|x|x/len).collect();
  let norm=vector::dot(&q,&q).sqrt();for x in &mut q{*x/=norm;}
  let mut z:Vec<f32>=self.wx0.chunks_exact(200).zip(&self.b0).map(|(w,b)|soft_leaky(vector::dot(w,&q)+b)).collect();
  for (i,l) in self.layers.iter().enumerate(){
   let last=i+1==self.layers.len();let mut next=Vec::with_capacity(l.out);
   for j in 0..l.out {let val=(vector::dot(&z,&l.w[j*l.dim..(j+1)*l.dim])+l.bias[j])+vector::dot(&q,&l.x[j*200..(j+1)*200]);
    next.push(if last{norm*val}else{soft_leaky(val)});}
   z=next;
  }
  z
 }
}
struct SharedSketch { k:usize,r:usize,full:bool,scale:f32,steps:usize,blend:f32,means:Vec<f32>,basis:Vec<f32>,w:Vec<f32>,sd:Vec<f32>,floor:Vec<f32>,mat:Vec<f32>,avg:Vec<f32>,zl:Vec<f32>,zh:f32,inv_n:Vec<f32> }
impl SharedSketch{
 fn new(path:&std::path::Path,c:usize)->Self{
  let a=floats(path);let mut at=0;let mut take=|n:usize|{let v=a[at..at+n].to_vec();at+=n;v};
  let h=take(7);let k=h[0] as usize;let r=h[1] as usize;let full=h[2]!=0.;let scale=h[3];let steps=h[4] as usize;let blend=h[5];let zh=h[6];
  let m=if full{r*(r+1)/2}else{r};let means=take(c*k*200);let basis=take(r*200);let w=take(c*k);let sd=take(c*k);let floor=take(c);let mat=take(c*m);let avg=take(c);let zl=take(c*k);let inv_n=take(c);assert_eq!(at,a.len());
  Self{k,r,full,scale,steps,blend,means,basis,w,sd,floor,mat,avg,zl,zh,inv_n}
 }
 fn predict(&self,raw:&[f32],table:&[f32])->Vec<f32>{
  let norm=vector::dot(raw,raw).sqrt();let q:Vec<f32>=raw[..200].iter().map(|x|x/norm).collect();
  let k=self.k;let r=self.r;let c=self.avg.len();let mu:Vec<f32>=self.means.chunks_exact(200).map(|x|vector::dot(&q,x)).collect();
  let z:Vec<f32>=self.basis.chunks_exact(200).map(|x|vector::dot(&q,x)).collect();let left=(1.-vector::dot(&z,&z)).max(0.);
  let v:Vec<f32>=if self.full{(0..r).flat_map(|i| (i..r).map(|j|z[i]*z[j]).collect::<Vec<_>>()).collect()}else{z.iter().map(|z|z*z).collect()};
  let m=v.len();let mut sd=Vec::with_capacity(c*k);let mut inv=Vec::with_capacity(c*k);
  for i in 0..c {
   let var=(vector::dot(&v,&self.mat[i*m..(i+1)*m])+left*self.floor[i]).max(1e-12);
   let f=(var/self.avg[i]).sqrt()*self.scale;
   for j in 0..k {let s=(self.sd[i*k+j]*f).max(0.005);sd.push(s);inv.push(s.recip());}
  }
  let (mut lo,mut hi)=(f32::NEG_INFINITY,f32::NEG_INFINITY);
  for j in 0..mu.len(){lo=lo.max(mu[j]+sd[j]*self.zl[j]);hi=hi.max(mu[j]+sd[j]*self.zh);}
  if !lo.is_finite() {lo=(0..mu.len()).map(|j|mu[j]-8.*sd[j]).fold(f32::INFINITY,f32::min);}
  for _ in 0..self.steps {
   let t=(lo+hi)*0.5;let mut cnt=0.;for j in 0..mu.len(){cnt+=self.w[j]*cdf((mu[j]-t)*inv[j],table);}if cnt>30. {lo=t;} else {hi=t;}
  }
  let t=(lo+hi)*0.5;
  let scores:Vec<f32>=if k==1 {(0..c).map(|i|(mu[i]-t)*inv[i]).collect()} else {(0..c).map(|i| (0..k).map(|j|{let a=i*k+j;self.w[a]*cdf((mu[a]-t)*inv[a],table)}).sum::<f32>()*self.inv_n[i]).collect()};
  let mut ix:Vec<usize>=(0..c).collect();ix.sort_by(|&i,&j|scores[i].total_cmp(&scores[j]).then(i.cmp(&j)));
  let mut rank=vec![0.;c];let mut start=0;while start<c {let mut end=start+1;while end<c && scores[ix[end]]==scores[ix[start]]{end+=1;}
   let val=(start+1+end) as f32*0.5/c as f32;for &i in &ix[start..end]{rank[i]=val;}start=end;}
  rank
 }
}
fn apple_check(data:&Data,dir:&std::path::Path,split:&str){
 let apple=Apple::new(&dir.join("apple_native.bin"));
 unsafe{scipy_openblas_set_num_threads(1);}
 let scores:Vec<u8>=data.queries.iter().flat_map(|q|apple.predict_blas(q).iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>()).collect();
 std::fs::write(dir.join(format!("apple_blas_{split}.bin")),scores).unwrap();
}
fn timed(data:&Data,layout:&Layout,dir:&std::path::Path,split:&str){
 let qn=data.queries.len();let c=layout.longest.len();let table=floats(&dir.join("tail.bin"));
 unsafe{scipy_openblas_set_num_threads(1);}
 let mut budgets:Vec<usize>=std::fs::read_to_string(dir.join("timing_budgets.txt")).unwrap().split_whitespace().map(|v|v.parse().unwrap()).collect();
 budgets.push(budgets[1]);
 let apple=Apple::new(&dir.join("apple_native.bin"));
 let compact=FastSketch::new(&dir.join("fast_0.bin"),c);let k8=FastSketch::new(&dir.join("fast_4.bin"),c);
 let sketches:Vec<_>=(0..4).map(|i|SharedSketch::new(&dir.join(format!("packed_{i}.bin")),c)).collect();
 let mut w=std::io::BufWriter::new(std::fs::File::create(dir.join(format!("timing_blas_{split}.csv"))).unwrap());use std::io::Write as _;
 writeln!(w,"model,round,q,ns,route_ns,scanned,reranked,hits").unwrap();
 for round in 0..4{
  let lim=if round==0 {100.min(qn)} else {qn};for qi in 0..lim{
   for m in 0..budgets.len(){
    let a=(m+round+qi)%budgets.len();let q=&data.queries[qi];let start=Instant::now();let qr=data.rotation.apply(q);
    let (pred,blend)=match a{0=>(None,1.),1=>(Some(apple.predict(q)),1.),2=>(Some(compact.predict(q,&table)),compact.blend),3=>(Some(k8.predict(q,&table)),k8.blend),8=>(Some(apple.predict_blas(q)),1.),_=>(Some(sketches[a-4].predict(q,&table)),sketches[a-4].blend)};
    BLEND.with(|v|v.set(blend));PRIORITY.with(|v|*v.borrow_mut()=pred);
    let route_ns=start.elapsed().as_nanos();let mut top=Nearest::new(K);layout.search(q,&qr,budgets[a],LIBRARY,&mut top,None);
    let ns=start.elapsed().as_nanos();let scanned=top.estimated;let reranked=top.reranked;
    let hits=top.into_sorted().iter().filter(|(_,d)|data.truth[qi].contains(&(*d as u32))).count();
    if round>0{writeln!(w,"{a},{round},{qi},{ns},{route_ns},{scanned},{reranked},{hits}").unwrap();}
   }
  }
 }
}
fn main() {
    let args:Vec<_>=std::env::args().collect();
    let dir=std::path::Path::new(&args[1]); let split=&args[2]; let mode=&args[3];
    let mut all=floats(&dir.join("x.bin")); let n=all.len()/DIMS;
    all.extend(floats(&dir.join(format!("q{split}.bin"))));
    let data=Data::from_all(n,all);
    let rows=data.rows();
    let built=vector::build_by(&rows,DIMS,SEED,1,None,None,n,Metric::Dot,Clustering::default());
    let layout=Layout::new(&data,&built,&|d|data.rotated(d),Encoding::Orthogonal,Route::Promise,true).with_axes(&data,MAX_AXES,vector::ROUTE);
    let lists=layout.longest.len();
    println!("n={n}, lists={lists}, split={split}, queries={}",data.queries.len());
    let path=dir.join("offsets.bin");
    let offsets:Vec<u8>=layout.offsets.iter().flat_map(|u|u.to_le_bytes()).collect();
    let docs:Vec<u8>=layout.docs.iter().flat_map(|u|u.to_le_bytes()).collect();
    if path.exists(){assert_eq!(std::fs::read(&path).unwrap(),offsets);assert_eq!(std::fs::read(dir.join("docs.bin")).unwrap(),docs);}
    else {std::fs::write(path,offsets).unwrap();std::fs::write(dir.join("docs.bin"),docs).unwrap();}
    // Original native priority (positive = high).
    let lr=&layout;
    let priorities:Vec<f32>=data.queries_rotated.iter().flat_map(|qr| {
         let qq=vector::dot(qr,qr);let length=qq.sqrt(); let layout=lr;
         (0..lists).map(move |c| {
            let a=Approach::new(vector::dot(qr,&layout.centroids[c*layout.p..(c+1)*layout.p]),layout.summaries.centroid_sq[c],qq);
            let len=layout.longest[c]*length;let up=(len.min(layout.list_spans[c].most(a.product,a.across))+ROUNDING*len).next_up();
            -vector::ROUTE.key(&a,layout.list_spans[c],layout.longest[c],up,length,layout.p)
         }).collect::<Vec<_>>()
    }).collect();
    std::fs::write(dir.join(format!("native_{split}.bin")),priorities.iter().flat_map(|f|f.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
    if mode=="export" {return;}
    if mode=="apple_check" {apple_check(&data,dir,split);return;}
    if mode=="timing" {timed(&data,&layout,dir,split);return;}
    if mode=="check" {
      let places=places(&layout); let view=library(&data,&built,&layout,&places);
      for b in [8,64,316] {check_against_library(&data,&built,&layout,&view,b);println!("native parity {b}: {} queries",data.queries.len());}
      return;
    }
    let choices=floats(&dir.join(format!("priorities_{split}.bin")));
    let qn=data.queries.len(); assert_eq!(choices.len()%(qn*lists),0);
    let mut w=std::io::BufWriter::new(std::fs::File::create(dir.join(format!("scans_{split}.csv"))).unwrap());
    use std::io::Write as _;
    writeln!(w,"mode,budget,q,scanned,reranked,hits").unwrap();
    let budgets:Vec<usize>=std::fs::read_to_string(dir.join(format!("budgets_{split}.txt"))).unwrap().split_whitespace().map(|x|x.parse().unwrap()).collect();
    for (model,pred) in choices.chunks_exact(qn*lists).enumerate(){
      for &budget in &budgets{
        for qi in 0..qn{
          PRIORITY.with(|v| *v.borrow_mut()=if model==0{None}else{Some(pred[qi*lists..(qi+1)*lists].to_vec())});
          let mut top=Nearest::new(K);
          layout.search(&data.queries[qi],&data.queries_rotated[qi],budget,LIBRARY,&mut top,None);
          let (scanned,reranked)=(top.estimated,top.reranked);
          let hits=top.into_sorted().iter().filter(|(_,d)|data.truth[qi].contains(&(*d as u32))).count();
          writeln!(w,"{model},{budget},{qi},{scanned},{reranked},{hits}").unwrap();
        }
      }
    }
}
/// What each part of the bounds, the order of lists and their clustering is worth, over the same codes
/// (a clustering's own, for each) and by the same search.
fn bounds(data: &Data, rounds: usize, spread: Spread, report: &mut Report) {
    use mips_bounds::Route::{Optimistic, Promise, Upper};
    let rows = data.rows();
    let own = &data.queries_rotated[..];
    let space = |d: usize| data.rotated(d);
    let build = |clustering: Clustering| {
        let started = Instant::now();
        let built = vector::build_by(&rows, DIMS, SEED, 1, None, None, data.n, Metric::Dot, clustering);
        (built, started.elapsed().as_secs_f64())
    };
    let layout = |built: &vector::Built, axes: usize, route: mips_bounds::Route| Layout::new(data, built, &space, Encoding::Orthogonal, Route::Promise, true).with_axes(data, axes, route);
    let (even, _) = build(Clustering::default());
    let mut seconds = build(Clustering::default()).1;
    // (How long the axes take by themselves: the build above has them.)
    let axes_seconds = {
        let lists = layout(&even, 0, Promise);
        let started = Instant::now();
        std::hint::black_box(lists.with_axes(data, MAX_AXES, Promise));
        started.elapsed().as_secs_f64()
    };
    let mut layouts: Vec<(String, Layout, Upgrades, f64)> = vec![
        ("before: 4".into(), Layout::new(data, &even, &space, Encoding::Orthogonal, Route::Promise, true), ALL, seconds - axes_seconds),
        ("fused, stops early".into(), layout(&even, 0, Promise), FUSED, seconds - axes_seconds),
    ];
    for axes in [1, 2, 4] {
        layouts.push((format!("fused + {axes} axes"), layout(&even, axes, Promise), LIBRARY, seconds));
    }
    for (name, route) in [("upper bound", Upper), ("optimistic, 0 deviations", Optimistic(0.0)), ("optimistic, 2", Optimistic(2.0)), ("optimistic, 3", Optimistic(3.0)), ("optimistic, 4 (the library's)", Optimistic(4.0)), ("optimistic, 6", Optimistic(6.0))] {
        layouts.push((format!("fused + 4 axes, by {name}"), layout(&even, 4, route), LIBRARY, seconds));
    }
    for (name, weighting, iterations) in [
        ("even, 16 rounds", Weighting::Even, 16),
        ("by length² to the mean, 8", Weighting::Mean, 8),
        ("by length² to the mean, 16", Weighting::Mean, 16),
        ("by length² to the axis, 8", Weighting::Axis, 8),
        ("by length² to the axis, 16", Weighting::Axis, 16),
    ] {
        let built;
        (built, seconds) = build(Clustering { weighting, iterations });
        layouts.push((format!("fused + 4 axes, clustered {name}"), layout(&built, 4, Promise), LIBRARY, seconds));
        layouts.push(("the same, by optimistic, 4".into(), layout(&built, 4, Optimistic(4.0)), LIBRARY, seconds));
    }
    let variants: Vec<Variant<'_>> = layouts.iter().map(|(name, layout, with, _)| Variant::new(name, layout, own, *with)).collect();
    let matched: Vec<(usize, bool)> = variants.iter().map(|v| v.matched(data)).collect();
    let mut runs: Vec<(usize, usize)> = matched.iter().map(|m| m.0).enumerate().collect();
    // And with every list in its budget: what the bounds alone leave.
    for nprobe in [FIXED[1], usize::MAX] {
        runs.extend((0..variants.len()).map(|v| (v, nprobe)));
    }
    let timed: Vec<Run<'_>> = runs
        .iter()
        .map(|&(v, nprobe)| -> Run<'_> {
            let v = &variants[v];
            Box::new(move |i| {
                let mut top = Nearest::new(K);
                v.layout.search(&data.queries[i], &v.queries[i], nprobe, v.with, &mut top, None);
                std::hint::black_box(top.into_sorted());
            })
        })
        .collect();
    let times = time(data.queries.len(), &timed, rounds);
    // Stopping early and the axes only save work: in one order of lists, every query finds what it finds
    // without either, at every budget.
    for nprobe in [matched[0].0, FIXED[1], usize::MAX] {
        let found = |v: &Variant<'_>| -> Vec<Vec<(f32, u64)>> {
            (0..data.queries.len())
                .into_par_iter()
                .map(|i| {
                    let mut top = Nearest::new(K);
                    v.layout.search(&data.queries[i], &v.queries[i], nprobe, v.with, &mut top, None);
                    top.into_sorted()
                })
                .collect()
        };
        let before = found(&variants[0]);
        for v in &variants[1..5] {
            assert!(found(v) == before, "{}: not what was found before, at {nprobe} probes", v.name);
        }
    }
    let mut results = Vec::new();
    for (part, chunk) in runs.chunks(variants.len()).enumerate() {
        report.line("");
        report.line(&["Bounds, orders and clusterings, at the fewest probes with recall@10 ≥ 0.997 (*: no number of probes reaches it):", "At 32 probes:", "At every list:"][part].to_string());
        report.line("");
        report.line("| Variant | Probes | Recall@10 | Lists reached | Skipped | Scanned | Stopped early | Codes scanned | Reranked | p50 ms | p99 ms | Bytes a vector | Build s |");
        report.line("| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
        for (i, &(v, nprobe)) in chunk.iter().enumerate() {
            let c = variants[v].count(data, nprobe);
            let (p50, p99) = times[part * variants.len() + i];
            let (name, layout, with, seconds) = &layouts[v];
            let probes = nprobe.min(layout.longest.len());
            let star = if part > 0 || matched[i].1 { "" } else { "*" };
            let bytes = layout.bytes(*with);
            report.line(&format!(
                "| {name} | {probes}{star} | {:.4} | {:.1} | {:.1} | {:.1} | {} | {} | {:.3}% | {p50:.4} | {p99:.4} | {bytes:.2} | {seconds:.2} |",
                c.recall, c.lists_reached, c.lists_skipped, c.lists_scanned, percent(c.stopped), percent(c.scanned), 100.0 * c.reranked
            ));
            results.push(json!({
                "variant": name, "at": (["matched recall", "32 probes", "every list"][part]), "reached_target": part > 0 || matched[i].1, "nprobe": probes, "recall_at_10": c.recall,
                "lists_reached": c.lists_reached, "lists_skipped": c.lists_skipped, "lists_scanned": c.lists_scanned, "stopped_early_share": c.stopped,
                "codes_scanned_share": c.scanned, "reranked_share": c.reranked, "p50_ms": p50, "p99_ms": p99, "index_bytes_per_vector": bytes, "build_seconds": seconds,
            }));
        }
    }
    report.line("");
    report.line(&format!("Stopped early or by axes, every query found what it did without, at {}, {} and every probe. The axes took {axes_seconds:.3} s of the build.", matched[0].0, FIXED[1]));

    // The budget a build measures with its own vectors, and one measured with queries like those asked
    // (half of them; what either finds is of the other half).
    let half = data.queries.len() / 2;
    let library = layout(&even, MAX_AXES, vector::ROUTE);
    let library = Variant::new("library", &library, own, LIBRARY);
    let budgets = [("the segment's own vectors (the default)", even.nprobe as usize), ("half of the queries, held apart", library.matched_of(data, 0..half).0)];
    let runs: Vec<Run<'_>> = budgets
        .iter()
        .map(|&(_, nprobe)| -> Run<'_> {
            let library = &library;
            Box::new(move |i| {
                let mut top = Nearest::new(K);
                library.layout.search(&data.queries[half + i], &own[half + i], nprobe, LIBRARY, &mut top, None);
                std::hint::black_box(top.into_sorted());
            })
        })
        .collect();
    let times = time(data.queries.len() - half, &runs, rounds);
    report.line("");
    report.line("The library's lists at a budget calibrated with:");
    report.line("");
    report.line("| Calibrated with | Probes | Recall@10 | Codes scanned | p50 ms | p99 ms |");
    report.line("| :--- | ---: | ---: | ---: | ---: | ---: |");
    let mut calibrated = Vec::new();
    for ((name, nprobe), (p50, p99)) in budgets.into_iter().zip(times) {
        let c = library.count_of(data, nprobe, half..data.queries.len());
        report.line(&format!("| {name} | {nprobe} | {:.4} | {} | {p50:.4} | {p99:.4} |", c.recall, percent(c.scanned)));
        calibrated.push(json!({ "calibrated_with": name, "nprobe": nprobe, "recall_at_10": c.recall, "codes_scanned_share": c.scanned, "p50_ms": p50, "p99_ms": p99 }));
    }
    report.line("");
    report.json.push(json!({ "lengths": spread.name, "bounds": results, "axes_seconds": axes_seconds, "calibrated": calibrated }));
}

fn run(data: &Data, rounds: usize, spread: Spread, report: &mut Report) {
    let started = Instant::now();
    let (n, queries) = (data.n, data.queries.len());
    let rows = data.rows();
    let directions = vector::build(&rows, DIMS, SEED, 1, None, None, n, Metric::Dot);
    let near = vector::build(&rows, DIMS, SEED, 1, None, None, n, Metric::Euclidean);
    let space = |d: usize| data.rotated(d);

    // Lifted: one more dimension, which is padded to twice as many.
    let lifted = data.lifted();
    let lifted_rows: Vec<(u32, VectorRef<'_>)> = lifted.chunks_exact(DIMS + 1).enumerate().map(|(i, v)| (i as u32, VectorRef::F32(v))).collect();
    let lifted_built = vector::build(&lifted_rows, DIMS + 1, SEED, 1, None, None, n, Metric::Euclidean);
    let lifted_rotation = Rotation::new(DIMS + 1, SEED);
    let lifted_rotated: Vec<f32> = lifted.par_chunks(DIMS + 1).flat_map_iter(|v| lifted_rotation.apply(v)).collect();
    let lifted_p = lifted_rotation.padded;
    let lifted_queries: Vec<Vec<f32>> = data.queries.iter().map(|q| lifted_rotation.apply(&q.iter().copied().chain([0.0]).collect::<Vec<f32>>())).collect();
    let lifted_layout = Layout::new(data, &lifted_built, &|d| &lifted_rotated[d * lifted_p..(d + 1) * lifted_p], Encoding::Translated, Route::Distance, false);

    let near_layout = Layout::new(data, &near, &space, Encoding::Translated, Route::Product, false);
    let translated = Layout::new(data, &directions, &space, Encoding::Translated, Route::Promise, false);
    let translated_sorted = Layout::new(data, &directions, &space, Encoding::Translated, Route::Promise, true);
    let best = Layout::new(data, &directions, &space, Encoding::TranslatedBest, Route::Promise, false);
    let best_sorted = Layout::new(data, &directions, &space, Encoding::TranslatedBest, Route::Promise, true);
    let original = Layout::new(data, &directions, &space, Encoding::Orthogonal, Route::Promise, false);
    let upgraded = Layout::new(data, &directions, &space, Encoding::Orthogonal, Route::Promise, true);
    let theirs = Layout::new(data, &directions, &space, Encoding::Orthogonal, Route::Promise, true).with_axes(data, MAX_AXES, vector::ROUTE);

    let own = &data.queries_rotated[..];
    let (lists, direct, blocks) = (Upgrades { lists: true, ..NONE }, Upgrades { direct: true, ..NONE }, Upgrades { blocks: true, ..NONE });
    let variants = [
        Variant::new("1a distance residual (Euclidean lists, x − c)", &near_layout, own, NONE),
        Variant::new("1b lifted to 257 dimensions (Euclidean lists, x − c)", &lifted_layout, &lifted_queries, NONE),
        Variant::new("2a same lists, translated x − c (as FAISS)", &translated, own, NONE),
        Variant::new("2a + all upgrades", &translated_sorted, own, ALL),
        Variant::new("2b same lists, translated x − mean, best query part", &best, own, NONE),
        Variant::new("2b + all upgrades", &best_sorted, own, ALL),
        Variant::new("3 original orthogonal x = λc + r", &original, own, NONE),
        Variant::new("4a 3 + signed list bounds", &original, own, lists),
        Variant::new("4b 3 + direct product bound", &original, own, direct),
        Variant::new("4c 3 + blocks by λ, skipped", &upgraded, own, blocks),
        Variant::new("4d 3 + signed lists + direct", &original, own, Upgrades { direct: true, ..lists }),
        Variant::new("4e 3 + all, blocks in document order", &original, own, ALL),
        Variant::new("4 upgraded: all", &upgraded, own, ALL),
        Variant::new("5 the library's: 4 + fused bounds, axes", &theirs, own, LIBRARY),
    ];
    let matched: Vec<(usize, bool)> = variants.iter().map(|v| v.matched(data)).collect();
    let mut runs: Vec<(&Variant<'_>, usize)> = variants.iter().zip(&matched).map(|(v, m)| (v, m.0)).collect();
    for nprobe in FIXED {
        runs.extend(variants.iter().map(|v| (v, nprobe)));
    }
    // The library's own search, at the upgraded variant's matched budget and the one it
    // calibrated: timed among the others.
    let last = matched.last().map_or(1, |m| m.0);
    let (places_by_along, places_by_document) = (places(&upgraded), places(&original));
    let view = library(data, &directions, &theirs, &places_by_along);
    let budgets = [("matched", last), ("calibrated", directions.nprobe as usize)];
    let timed: Vec<Run<'_>> = runs
        .iter()
        .map(|&(v, nprobe)| -> Run<'_> {
            Box::new(move |i| {
                let mut top = Nearest::new(K);
                v.layout.search(&data.queries[i], &v.queries[i], nprobe, v.with, &mut top, None);
                std::hint::black_box(top.into_sorted());
            })
        })
        .chain(budgets.iter().map(|&(_, nprobe)| -> Run<'_> {
            let (data, view) = (data, &view);
            Box::new(move |i| {
                let mut top = Nearest::new(K);
                view.search_rotated(&data.queries[i], &data.queries_rotated[i], 0, &|_| true, None, &mut top, nprobe, 1.0, &Stop::NEVER);
                std::hint::black_box(top.into_sorted());
            })
        }))
        .collect();
    let times = time(queries, &timed, rounds);

    let mut results = Vec::new();
    for (part, chunk) in runs.chunks(variants.len()).enumerate() {
        report.line("");
        report.line(&if part == 0 { format!("At the fewest probes with recall@{K} ≥ {TARGET} (*: no number of probes reaches it; the fewest that reach as much as all do):") } else { format!("At {} probes:", FIXED[part - 1]) });
        report.line("");
        report.line("| Variant | Probes | Recall@10 | Missed: not probed | Missed: by a bound | p50 ms | p99 ms | Codes scanned | Reranked | Bytes a vector + row |");
        report.line("| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
        for (i, (v, nprobe)) in chunk.iter().enumerate() {
            let c = v.count(data, *nprobe);
            let (p50, p99) = times[part * variants.len() + i];
            let reached = part > 0 || matched[i].1;
            let bytes = v.layout.bytes(v.with);
            report.line(&format!(
                "| {} | {nprobe}{} | {:.4} | {:.4} | {:.4} | {p50:.4} | {p99:.4} | {} | {:.3}% | {bytes:.1} + {} |",
                v.name, if reached { "" } else { "*" }, c.recall, c.probe_misses / K as f64, c.bound_misses / K as f64, percent(c.scanned), 100.0 * c.reranked, 2 * DIMS
            ));
            results.push(json!({
                "variant": v.name, "at": if part == 0 { "matched recall".to_string() } else { format!("{nprobe} probes") }, "reached_target": reached, "nprobe": nprobe, "recall_at_10": c.recall,
                "probe_miss_share": c.probe_misses / K as f64, "bound_miss_share": c.bound_misses / K as f64, "p50_ms": p50, "p99_ms": p99,
                "codes_scanned_share": c.scanned, "reranked_share": c.reranked, "lists_skipped_per_query": c.lists_skipped, "index_bytes_per_vector": bytes, "row_bytes_per_vector": 2 * DIMS,
            }));
        }
    }

    report.line("");
    let mut library_rows = Vec::new();
    for (i, (what, nprobe)) in budgets.into_iter().enumerate() {
        check_against_library(data, &directions, &theirs, &view, nprobe);
        let (p50, p99) = times[runs.len() + i];
        let c = variants[variants.len() - 1].count(data, nprobe);
        report.line(&format!("The library's `search_lists`, {what} ({nprobe} probes): recall {:.4}, p50 {p50:.4} ms, p99 {p99:.4} ms, {} of codes scanned; the same results, codes scanned and reranks as variant 5 for every query.", c.recall, percent(c.scanned)));
        library_rows.push(json!({ "at": what, "nprobe": nprobe, "recall_at_10": c.recall, "p50_ms": p50, "p99_ms": p99, "codes_scanned_share": c.scanned, "reranked_share": c.reranked }));
    }

    let filters = filtered(data, &[("document", library(data, &directions, &original, &places_by_document)), ("λ", view)], rounds, report);

    // The query's quantization, at the upgraded variant's matched probes.
    let codes: Vec<u64> = {
        let words = upgraded.p / 64;
        let mut codes = vec![0; n * words];
        for c in 0..upgraded.longest.len() {
            let first = upgraded.blocked.starts[c] as usize * upgraded.blocked.block;
            for (k, j) in (upgraded.offsets[c] as usize..upgraded.offsets[c + 1] as usize).enumerate() {
                vector::unblock(&upgraded.blocked.bytes[first..], upgraded.blocked.block, k, &mut codes[j * words..(j + 1) * words]);
            }
        }
        codes
    };
    report.line("");
    report.line(&format!("The query's part across the centroid, quantized (variant 4's codes, {last} lists scanned whole, paired: the same queries, lists and codes):"));
    report.line("");
    report.line("| Query | ε | Pairs under their bound's true value | Of true neighbours | RMS error | Recall@10 | Reranked a query |");
    report.line("| :--- | ---: | ---: | ---: | ---: | ---: | ---: |");
    let mut quantized = Vec::new();
    for epsilon in [1.9f32, 2.5, 3.0] {
        for (name, how) in [("exact float", Quantized::Exact), ("4 bits, to the nearest", Quantized::Nearest), ("4 bits, at random", Quantized::Random)] {
            let each: Vec<Paired> = (0..queries).into_par_iter().map(|q| paired(data, &upgraded, &codes, q, last, how, epsilon)).collect();
            let sum = |f: &dyn Fn(&Paired) -> usize| each.iter().map(f).sum::<usize>() as f64;
            let pairs = sum(&|p| p.pairs);
            let (all, of_true) = (sum(&|p| p.violations) / pairs, sum(&|p| p.neighbour_violations) / sum(&|p| p.neighbour_pairs).max(1.0));
            let rms = (each.iter().map(|p| p.squared_error).sum::<f64>() / pairs).sqrt();
            let (recall, reranked) = (sum(&|p| p.found) / (queries * K) as f64, sum(&|p| p.reranked) / queries as f64);
            report.line(&format!("| {name} | {epsilon} | {:.4}% | {:.4}% | {rms:.5} | {recall:.4} | {reranked:.1} |", 100.0 * all, 100.0 * of_true));
            quantized.push(json!({ "query": name, "epsilon": epsilon, "violation_rate": all, "violation_rate_true_neighbours": of_true, "pairs": pairs, "rms_error": rms, "recall_at_10": recall, "reranked_per_query": reranked }));
        }
    }
    let mut end = String::new();
    write!(end, "\n_{} lists by direction; {:.0} s for this distribution._\n", upgraded.longest.len(), started.elapsed().as_secs_f64()).expect("a string takes it");
    report.line(&end);
    report.json.push(json!({ "lengths": spread.name, "results": results, "library": library_rows, "filters": filters, "query_quantization": quantized }));
}
