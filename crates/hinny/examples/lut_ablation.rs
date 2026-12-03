//! What making a query's lookup tables for every list costs, and what making them once would.
//!
//!   cargo run --release -p hinny --example lut_ablation -- npy FILE.npy QUERIES.npy [N]   (float32 rows)
//!   cargo run --release -p hinny --example lut_ablation -- synthetic N DIMS
//!
//! A search quantizes the query's residual q − c to 4 bits for every list it probes, and makes the
//! 16-entry tables its codes are scored with of that (`QueryCode::set`). The first table here is
//! what share of a search that is, at 1, 32, 128 and 256 lists: each part timed alone, over
//! exactly the lists the search scanned, beside the search's own time.
//!
//! The second compares it with tables made once, of the query itself. A code is of r = x − c, and
//! ⟨ō, q − c⟩ = ⟨ō, q⟩ − ⟨ō, c⟩, whose second part is a vector's own and can be stored. Here it is
//! folded into what an estimate reads of a vector, which takes no more room than it does now:
//!
//!   d² ≥ ‖q − c‖² + C − A·⟨ō, q⟩ − B·ε‖q − c‖,
//!   A = 2‖r‖ / ⟨ō, o⟩,  B = 2‖r‖·√(1 − ⟨ō, o⟩²) / ⟨ō, o⟩,  C = ‖r‖² + A·⟨ō, c⟩
//!
//! `per list` is the same loop and the same kernel with a residual's tables (C without ⟨ō, c⟩), so
//! the two differ in the tables alone; `search` is the library's. The error of 4 bits is a share
//! of the range they span, so a residual shorter than the query is quantized finer: that is what
//! one table gives up, and `bounds over` (the share of lower bounds over the true distance, of
//! every code scored), the rows read and recall say how much it is.
//!
//! OFFSET=X adds X times the vectors' mean length along one direction to every vector and query,
//! as embeddings that share much of their direction have it: the residuals are then short beside
//! the query, which is what one table is worst at.
//!
//! Cosine. Every query's time is the best of its rounds, the variants in turns.

use std::hint::black_box;
use std::time::Instant;

use hinny::Metric;
use hinny::vector::{self, Blocked, Built, Nearest, Pre, QueryCode, Rotation, Rows, VectorRef, View};

#[allow(dead_code)]
#[path = "support/clustered.rs"]
mod clustered;
#[path = "support/npy.rs"]
mod npy;

const K: usize = 10;
const PROBES: [usize; 4] = [1, 32, 128, 256];
/// `vector`'s error-bound constant.
const EPSILON: f32 = 3.0;

/// What one lower bound reads of a vector (see above); as long as `Pre`.
#[derive(Clone, Copy)]
#[repr(C)]
struct Terms {
    a: f32,
    b: f32,
    c: f32,
    ones: f32,
}

struct Lists {
    dims: usize,
    rotation: Rotation,
    built: Built,
    blocked: Blocked,
    rows: Vec<u32>,
    full: Vec<u16>,
    /// With ⟨ō, c⟩ (one table), and without (a table per list).
    once: Vec<Terms>,
    each: Vec<Terms>,
}

#[derive(Clone, Copy, PartialEq)]
enum Tables {
    PerList,
    Once,
}

#[derive(Default)]
struct Counts {
    scored: usize,
    read: usize,
    found: usize,
}

impl Lists {
    fn new(data: &[f32], dims: usize) -> Lists {
        let seed = 0x5EED_F0F0 ^ dims as u64;
        let halves = vector::to_f16(data);
        let refs: Vec<(u32, VectorRef)> = halves.chunks_exact(dims).enumerate().map(|(i, v)| (i as u32, VectorRef::F16(v))).collect();
        let built = vector::build(&refs, dims, seed, 1, None, None, refs.len(), Metric::Cosine);
        let rotation = Rotation::new(dims, seed);
        let p = rotation.padded;
        let words = p / 64;
        let blocked = Blocked::new(&built.codes, &built.offsets, words);
        let mut rows = vec![u32::MAX; refs.len()];
        built.docs.iter().enumerate().for_each(|(j, &d)| rows[d as usize] = j as u32);
        let full = built.docs.iter().flat_map(|&d| halves[d as usize * dims..(d as usize + 1) * dims].iter().copied()).collect();
        let (mut once, mut each) = (Vec::with_capacity(refs.len()), Vec::with_capacity(refs.len()));
        for c in 0..built.radius.len() {
            let centroid = &built.centroids[c * p..(c + 1) * p];
            for j in built.offsets[c] as usize..built.offsets[c + 1] as usize {
                let code = &built.codes[j * words..(j + 1) * words];
                // ⟨ō, c⟩, where ō is ±1/√p by the code's bits.
                let along: f32 = centroid.iter().enumerate().map(|(i, x)| if code[i / 64] >> (i % 64) & 1 == 1 { *x } else { -x }).sum::<f32>() / (p as f32).sqrt();
                let Pre { inv_ip, err, norm, ones } = built.pre[j];
                let a = 2.0 * norm * inv_ip;
                let terms = Terms { a, b: 2.0 * norm * err, c: norm * norm, ones };
                each.push(terms);
                once.push(Terms { c: terms.c + a * along, ..terms });
            }
        }
        Lists { dims, rotation, built, blocked, rows, full, once, each }
    }

    fn view(&self) -> View<'_> {
        let b = &self.built;
        View {
            rotation: &self.rotation,
            centroids: &b.centroids,
            radius: &b.radius,
            offsets: &b.offsets,
            docs: &b.docs,
            pre: &b.pre,
            blocks: &self.blocked.bytes,
            starts: &self.blocked.starts,
            block: self.blocked.block,
            rows: &self.rows,
            by_code: true,
            full: Rows::F16(&self.full),
            nprobe: b.nprobe as usize,
            budgets: b.budgets,
            metric: b.metric,
            along: &b.along,
            longest: &b.longest,
            list_spans: &b.list_spans,
            block_spans: &b.block_spans,
            summaries: b.summaries.as_ref(),
        }
    }

    /// The centroids nearest first, as far as `nprobe` (squared distance, list).
    fn rank(&self, qr: &[f32], nprobe: usize) -> Vec<(f32, usize)> {
        let p = self.rotation.padded;
        let mut order: Vec<(f32, usize)> = self.built.centroids.chunks_exact(p).map(|c| vector::dist2(qr, c)).zip(0..).collect();
        let n = nprobe.min(order.len());
        let nearer = |a: &(f32, usize), b: &(f32, usize)| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1));
        if n < order.len() {
            order.select_nth_unstable_by(n - 1, nearer);
        }
        order.truncate(n);
        order.sort_unstable_by(nearer);
        order
    }

    /// The library's search (`vector::search_lists`, without what it does for filters, several
    /// segments and dot product), with either kind of tables. `over`: how many lower bounds were
    /// over the true distance, of every code scored (slow, so only when asked for).
    fn search(&self, q: &[f32], nprobe: usize, tables: Tables, top: &mut Nearest, mut over: Option<&mut usize>) {
        let (b, p) = (&self.built, self.rotation.padded);
        let qr = self.rotation.apply(q);
        let order = self.rank(&qr, nprobe);
        let zero = vec![0f32; p];
        let mut qc: Option<QueryCode> = None;
        let mut weighted = [0u32; 32];
        let mut lows = [0f32; 32];
        let mut candidates: Vec<(f32, u32)> = Vec::new();
        let epsilon = EPSILON / ((p - 1) as f32).sqrt();
        let terms = if tables == Tables::Once { &self.once } else { &self.each };
        for &(cd2, c) in &order {
            let (start, end) = (b.offsets[c] as usize, b.offsets[c + 1] as usize);
            let distance = cd2.sqrt();
            let least = (distance - b.radius[c]).max(0.0);
            if start == end || top.len() >= K && least * least > top.threshold() {
                continue;
            }
            let qc = match (&mut qc, tables) {
                (Some(qc), Tables::Once) => qc,
                (Some(qc), Tables::PerList) => {
                    qc.set(&qr, &b.centroids[c * p..(c + 1) * p]);
                    qc
                }
                (none, Tables::Once) => none.insert(QueryCode::new(&qr, &zero)),
                (none, Tables::PerList) => none.insert(QueryCode::new(&qr, &b.centroids[c * p..(c + 1) * p])),
            };
            let (per_weight, per_one, shift) = qc.linear();
            let (w, o, s, e) = (qc.norm * per_weight, qc.norm * per_one, qc.norm * shift, epsilon * distance);
            candidates.clear();
            for (i, block) in (b.docs[start..end].chunks(32).zip(terms[start..end].chunks(32))).enumerate() {
                let at = (self.blocked.starts[c] as usize + i) * self.blocked.block;
                qc.weighted_block(&self.blocked.bytes[at..at + self.blocked.block], &mut weighted);
                top.estimated += block.0.len();
                for ((low, t), &sum) in lows.iter_mut().zip(block.1).zip(&weighted) {
                    *low = cd2 + t.c - t.a * (sum as f32 * w + t.ones * o - s) - t.b * e;
                }
                let threshold = top.threshold();
                let mut passed = lows.iter().take(block.0.len()).enumerate().fold(0u32, |m, (k, &low)| m | ((low < threshold) as u32) << k);
                if let Some(over) = over.as_deref_mut() {
                    *over += (0..block.0.len()).filter(|&k| lows[k] > vector::dist2_f16(q, self.row(start + i * 32 + k)) + 1e-4).count();
                }
                while passed != 0 {
                    let k = passed.trailing_zeros() as usize;
                    passed &= passed - 1;
                    candidates.push((lows[k], (start + i * 32 + k) as u32));
                }
            }
            // (The library goes by the estimate; by the bound plus its slack, which is that.)
            candidates.sort_by(|x, y| (x.0 + terms[x.1 as usize].b * e).total_cmp(&(y.0 + terms[y.1 as usize].b * e)));
            for (n, &(low, j)) in candidates.iter().enumerate() {
                if let Some(&(_, ahead)) = candidates.get(n + 4).filter(|c| c.0 < top.threshold()) {
                    Rows::F16(&self.full).prefetch(ahead as usize, self.dims);
                }
                if low <= top.threshold() {
                    top.reranked += 1;
                    top.offer(vector::dist2_f16(q, self.row(j as usize)), b.docs[j as usize] as u64);
                }
            }
        }
    }

    fn row(&self, j: usize) -> &[u16] {
        &self.full[j * self.dims..(j + 1) * self.dims]
    }
}

/// The least of each query's times, in microseconds, over rounds.
struct Times(Vec<f64>);
impl Times {
    fn new(n: usize) -> Times {
        Times(vec![f64::MAX; n])
    }
    fn time<T>(&mut self, i: usize, f: impl FnOnce() -> T) -> T {
        let t = Instant::now();
        let out = f();
        self.0[i] = self.0[i].min(t.elapsed().as_secs_f64() * 1e6);
        out
    }
    fn mean(&self) -> f64 {
        self.0.iter().sum::<f64>() / self.0.len() as f64
    }
    fn at(&self, share: usize) -> f64 {
        let mut sorted = self.0.clone();
        sorted.sort_by(f64::total_cmp);
        sorted[sorted.len() * share / 100]
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut data, mut queries, dims) = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["npy", file, queries, ref n @ ..] => {
            let ((mut data, dims), (queries, qd)) = (npy::read_npy(file), npy::read_npy(queries));
            assert_eq!(dims, qd, "queries of another dimension");
            if let [n] = n {
                data.truncate(n.parse::<usize>().expect("N") * dims);
            }
            (data, queries, dims)
        }
        ["synthetic", n, dims] => {
            let (n, dims): (usize, usize) = (n.parse().expect("N"), dims.parse().expect("DIMS"));
            let (mut data, _) = clustered::synthetic(n + 300, dims);
            let queries = data.split_off(n * dims);
            (data, queries, dims)
        }
        _ => panic!("usage: lut_ablation npy FILE QUERIES [N] | synthetic N DIMS"),
    };
    queries.truncate(300 * dims);
    if let Some(offset) = std::env::var("OFFSET").ok().map(|x| x.parse::<f32>().expect("OFFSET")) {
        let length = data.chunks_exact(dims).map(|v| vector::dot(v, v).sqrt()).sum::<f32>() / (data.len() / dims) as f32;
        // (A direction of no axis: signs, by the bits of multiples of a large odd number.)
        let along = |i: usize| if (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 63 == 0 { 1.0 } else { -1.0 };
        for v in data.chunks_exact_mut(dims).chain(queries.chunks_exact_mut(dims)) {
            v.iter_mut().enumerate().for_each(|(i, x)| *x += offset * length * along(i) / (dims as f32).sqrt());
        }
    }
    for v in data.chunks_exact_mut(dims).chain(queries.chunks_exact_mut(dims)) {
        assert!(vector::normalize(v), "a vector of no length");
    }
    let lists = Lists::new(&data, dims);
    let p = lists.rotation.padded;
    let m = queries.len() / dims;
    println!("{} vectors × {dims} dimensions ({p} wide), {} lists, {m} queries\n", data.len() / dims, lists.built.radius.len());

    println!("Share of a search (µs, means of each query's best; every part timed alone over the lists the search scanned):");
    println!("| lists probed | search | rotate + rank centroids | quantize + tables | score codes | bounds + rerank (the rest) | quantize + tables, share | ns a list |");
    println!("|---:|---:|---:|---:|---:|---:|---:|---:|");
    for nprobe in PROBES {
        let mut t: [Times; 4] = std::array::from_fn(|_| Times::new(m));
        let mut scanned = 0usize;
        for round in 0..15 {
            for (i, q) in queries.chunks_exact(dims).enumerate() {
                let view = lists.view();
                let mut top = Nearest::new(K);
                t[0].time(i, || view.search(q, 0, &|_| true, &mut top, nprobe));
                let mut top = Nearest::traced(K);
                view.search(q, 0, &|_| true, &mut top, nprobe);
                let probed = top.probed.unwrap_or_default();
                let qr = t[1].time(i, || {
                    let qr = lists.rotation.apply(q);
                    black_box(lists.rank(&qr, nprobe));
                    qr
                });
                let centroid = |c: u32| &lists.built.centroids[c as usize * p..(c as usize + 1) * p];
                let mut qc = QueryCode::new(&qr, centroid(probed[0].1));
                t[2].time(i, || {
                    for &(_, c) in &probed {
                        qc.set(&qr, centroid(c));
                        black_box(&qc);
                    }
                });
                t[3].time(i, || {
                    let mut weighted = [0u32; 32];
                    for &(_, c) in &probed {
                        for at in lists.blocked.starts[c as usize] as usize..lists.blocked.starts[c as usize + 1] as usize {
                            qc.weighted_block(&lists.blocked.bytes[at * lists.blocked.block..(at + 1) * lists.blocked.block], &mut weighted);
                            black_box(&weighted);
                        }
                    }
                });
                if round == 0 {
                    scanned += probed.len();
                }
            }
        }
        let [search, rank, set, score] = t.each_ref().map(Times::mean);
        println!("| {nprobe} | {search:.1} | {rank:.1} | {set:.1} | {score:.1} | {:.1} | {:.1}% | {:.0} |", search - rank - set - score, 100.0 * set / search, set * 1000.0 * m as f64 / scanned as f64);
    }

    let exact: Vec<Vec<u64>> = queries
        .chunks_exact(dims)
        .map(|q| {
            let mut top = Nearest::new(K);
            data.chunks_exact(dims).enumerate().for_each(|(i, v)| top.offer(vector::dist2(q, v), i as u64));
            top.into_sorted().into_iter().map(|(_, id)| id).collect()
        })
        .collect();
    println!("\nTables per list against tables made once:");
    println!("| lists probed | tables | recall@10 | p50 µs | p99 µs | codes scored | rows read | bounds over |");
    println!("|---:|---|---:|---:|---:|---:|---:|---:|");
    for nprobe in PROBES {
        let mut t: [Times; 3] = std::array::from_fn(|_| Times::new(m));
        let mut counts: [Counts; 3] = Default::default();
        for round in 0..15 {
            for (i, q) in queries.chunks_exact(dims).enumerate() {
                for turn in 0..3 {
                    let which = (round + turn) % 3;
                    let mut top = Nearest::new(K);
                    t[which].time(i, || match which {
                        0 => lists.view().search(q, 0, &|_| true, &mut top, nprobe),
                        1 => lists.search(q, nprobe, Tables::PerList, &mut top, None),
                        _ => lists.search(q, nprobe, Tables::Once, &mut top, None),
                    });
                    if round == 0 {
                        counts[which].scored += top.estimated;
                        counts[which].read += top.reranked;
                        counts[which].found += top.into_sorted().iter().filter(|(_, id)| exact[i].contains(id)).count();
                    }
                }
            }
        }
        for (which, name) in ["per list, `search`", "per list", "once"].into_iter().enumerate() {
            let over = (which > 0).then(|| {
                let (mut over, mut scored) = (0, 0);
                for q in queries.chunks_exact(dims) {
                    let mut top = Nearest::new(K);
                    lists.search(q, nprobe, if which == 1 { Tables::PerList } else { Tables::Once }, &mut top, Some(&mut over));
                    scored += top.estimated;
                }
                100.0 * over as f64 / scored as f64
            });
            println!(
                "| {nprobe} | {name} | {:.4} | {:.1} | {:.1} | {} | {:.1} | {} |",
                counts[which].found as f64 / (m * K) as f64,
                t[which].at(50),
                t[which].at(99),
                counts[which].scored / m,
                counts[which].read as f64 / m as f64,
                over.map_or(String::new(), |o| format!("{o:.3}%")),
            );
        }
    }
}
