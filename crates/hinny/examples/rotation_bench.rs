//! What coding vectors in a multiple of 64 dimensions instead of a power of two does: the same
//! vectors indexed at both widths, in one process, and searched in turns.
//!
//!   cargo run --release -p hinny --example rotation_bench -- npy FILE.npy QUERIES.npy   (float32 rows)
//!   cargo run --release -p hinny --example rotation_bench -- synthetic N DIMS
//!
//! Cosine. Prints, for each width: what a vector's code takes, the time to rotate one and to
//! build the index (best of BUILDS, 3), the share of RaBitQ's lower bounds over the true distance,
//! and at the calibrated budget and at fixed ones, recall@10, the median and 99th percentile of
//! a search, the codes scored and the rows read at full precision.

use std::hint::black_box;
use std::time::Instant;

use hinny::Metric;
use hinny::rotation::{power_width, width};
use hinny::vector::{self, Blocked, Built, Nearest, QueryCode, Rotation, Rows, View};

#[allow(dead_code)]
#[path = "support/clustered.rs"]
mod clustered;
#[path = "support/npy.rs"]
mod npy;

const K: usize = 10;

struct Side {
    padded: usize,
    rotation: Rotation,
    built: Built,
    blocked: Blocked,
    rows: Vec<u32>,
    /// Rows in half precision, in the codes' order, as a segment has them.
    full: Vec<u16>,
    seconds: f64,
}

impl Side {
    fn new(data: &[f32], dims: usize, padded: usize, builds: usize) -> Side {
        let seed = 0x5EED_F0F0 ^ dims as u64;
        let halves = vector::to_f16(data);
        let refs: Vec<(u32, vector::VectorRef)> = halves.chunks_exact(dims).enumerate().map(|(i, v)| (i as u32, vector::VectorRef::F16(v))).collect();
        let mut best: Option<(f64, Built)> = None;
        for _ in 0..builds {
            let t = Instant::now();
            let built = vector::build_wide(&refs, dims, padded, seed, 1, None, None, refs.len(), Metric::Cosine);
            let seconds = t.elapsed().as_secs_f64();
            if best.as_ref().is_none_or(|b| seconds < b.0) {
                best = Some((seconds, built));
            }
        }
        let (seconds, built) = best.expect("at least one build");
        let blocked = Blocked::new(&built.codes, &built.offsets, padded / 64);
        let mut rows = vec![u32::MAX; refs.len()];
        built.docs.iter().enumerate().for_each(|(j, &d)| rows[d as usize] = j as u32);
        let full = built.docs.iter().flat_map(|&d| halves[d as usize * dims..(d as usize + 1) * dims].iter().copied()).collect();
        Side { padded, rotation: Rotation::of_width(dims, padded, seed), built, blocked, rows, full, seconds }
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

    /// The share of lower bounds over the true distance, among each query's vectors in its
    /// nearest list.
    fn over(&self, queries: &[f32], dims: usize) -> (f64, usize) {
        let (b, p) = (&self.built, self.padded);
        let (mut over, mut n) = (0usize, 0usize);
        let mut weighted = [0u32; 32];
        for q in queries.chunks_exact(dims) {
            let qr = self.rotation.apply(q);
            let c = vector::nearest(&qr, &b.centroids, p);
            let qc = QueryCode::new(&qr, &b.centroids[c * p..(c + 1) * p]);
            for (i, j) in (b.offsets[c] as usize..b.offsets[c + 1] as usize).enumerate() {
                if i % 32 == 0 {
                    let at = (self.blocked.starts[c] as usize + i / 32) * self.blocked.block;
                    qc.weighted_block(&self.blocked.bytes[at..at + self.blocked.block], &mut weighted);
                }
                let low = qc.estimate_weighted(weighted[i % 32], &b.pre[j]).1;
                over += (low > vector::dist2_f16(q, &self.full[j * dims..(j + 1) * dims]) + 1e-4) as usize;
                n += 1;
            }
        }
        (over as f64 / n as f64, n)
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut data, mut queries, dims) = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["npy", file, queries] => {
            let ((data, dims), (queries, qd)) = (npy::read_npy(file), npy::read_npy(queries));
            assert_eq!(dims, qd, "queries of another dimension");
            (data, queries, dims)
        }
        ["synthetic", n, dims] => {
            let (n, dims): (usize, usize) = (n.parse().expect("N"), dims.parse().expect("DIMS"));
            let (mut data, _) = clustered::synthetic(n + 500, dims);
            let queries = data.split_off(n * dims);
            (data, queries, dims)
        }
        _ => panic!("usage: rotation_bench npy FILE QUERIES | synthetic N DIMS"),
    };
    queries.truncate(500 * dims);
    for v in data.chunks_exact_mut(dims).chain(queries.chunks_exact_mut(dims)) {
        assert!(vector::normalize(v), "a vector of no length");
    }
    let builds = std::env::var("BUILDS").map_or(3, |b| b.parse().expect("BUILDS"));
    let n = data.len() / dims;
    let sides: Vec<Side> = [power_width(dims), width(dims)].into_iter().map(|p| Side::new(&data, dims, p, builds)).collect();
    println!("{n} vectors × {dims} dimensions, {} queries", queries.len() / dims);

    let exact: Vec<Vec<u64>> = queries
        .chunks_exact(dims)
        .map(|q| {
            let mut top = Nearest::new(K);
            data.chunks_exact(dims).enumerate().for_each(|(i, v)| top.offer(vector::dist2(q, v), i as u64));
            top.into_sorted().into_iter().map(|(_, id)| id).collect()
        })
        .collect();

    for s in &sides {
        let mut best = f64::MAX;
        for _ in 0..20 {
            let t = Instant::now();
            for q in queries.chunks_exact(dims) {
                black_box(s.rotation.apply(q));
            }
            best = best.min(t.elapsed().as_nanos() as f64 / (queries.len() / dims) as f64);
        }
        let (over, bounds) = s.over(&queries, dims);
        println!(
            "{:>5} wide: {:>4} bytes of code a vector, {} lists; rotated in {:.0} ns, built in {:.2} s; {:.3}% of {bounds} bounds over the truth",
            s.padded,
            s.padded / 8,
            s.built.radius.len(),
            best,
            s.seconds,
            100.0 * over,
        );
    }
    for nprobe in [0usize, 8, 16, 32, 64, 128] {
        // Every query at both widths, one after the other, the order swapped every round; a
        // query's time is the best of its rounds (the rest is the machine's other work).
        let mut times = vec![vec![f64::MAX; queries.len() / dims]; 2];
        let (mut found, mut scored, mut read) = ([0usize; 2], [0usize; 2], [0usize; 2]);
        let rounds = 9;
        for round in 0..rounds {
            for (i, q) in queries.chunks_exact(dims).enumerate() {
                for turn in 0..2 {
                    let side = (round + turn) % 2;
                    let view = sides[side].view();
                    let mut top = Nearest::new(K);
                    let t = Instant::now();
                    view.search(q, 0, &|_| true, &mut top, nprobe);
                    times[side][i] = times[side][i].min(t.elapsed().as_secs_f64() * 1e6);
                    if round == 0 {
                        scored[side] += top.estimated;
                        read[side] += top.reranked;
                        found[side] += top.into_sorted().iter().filter(|(_, id)| exact[i].contains(id)).count();
                    }
                }
            }
        }
        for (side, s) in sides.iter().enumerate() {
            times[side].sort_by(f64::total_cmp);
            let m = exact.len();
            println!(
                "nprobe {:>4}, {:>4} wide: recall@10 {:.4}  p50 {:>7.1} µs  p99 {:>7.1} µs  codes scored {:>7.0}  rows read {:>6.1}",
                if nprobe == 0 { format!("{}*", s.built.nprobe) } else { nprobe.to_string() },
                s.padded,
                found[side] as f64 / (m * K) as f64,
                times[side][m / 2],
                times[side][m * 99 / 100],
                scored[side] as f64 / m as f64,
                read[side] as f64 / m as f64,
            );
        }
    }
}
