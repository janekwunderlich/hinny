//! How a dot-product index ages as it grows: built once, then appended to and merged up to four
//! times its size, against one built afresh from the same vectors.
//!
//!   cargo run --release -p hinny --example lsm_aging [INITIAL [DIMS [SPREAD]]]
//!
//! Defaults: 50000 vectors at first, 128 dimensions, lengths spread over a factor of 10 (each
//! vector's by itself, or with SPREAD_BY=topic a topic's by the same factor). Growth is 15 batches
//! of a fifth of INITIAL, each flushed and then merged as the default policy has it.
//!
//! Two runs. `same`: what arrives is distributed like what was there. `drift`: each topic's centre
//! moves and lengths grow, linearly from the first appended vector to the last, by DRIFT
//! (default 0.5) times a normal step a dimension and to (1 + DRIFT) times as long.
//!
//! Merges copy codes while the centroid generation lasts: until the namespace holds four times
//! what it was trained for. So the index is compared twice: one batch before that (a fork of it
//! merged into one segment, still on the first generation), and at four times, where the merge of
//! everything trains the next generation.
//!
//! Queries are 1,000 held-out vectors distributed like what the index holds at that step, and
//! recall is against an exhaustive f32 search of this program's own. Latencies are of one query
//! at a time from one thread; a search may still use the query pool. On macOS merges run at
//! background priority (efficiency cores) and flushes don't, so their times aren't comparable
//! core for core.

use std::collections::HashSet;
use std::io;
use std::path::Path;
use std::time::Instant;

use hinny::Metric;
use hinny::index::{Doc, Index, Op};

include!("support/clustered.rs");

const QUERIES: usize = 1000;
const K: usize = 10;
const STEPS: usize = 15;
const BATCH: usize = 1000;

/// The vectors in order of arrival, and queries, which take their drift from a place in it.
struct Data {
    dims: usize,
    initial: usize,
    total: usize,
    rows: Vec<f32>,
    /// Undrifted queries, and each one's topic.
    queries: Vec<f32>,
    query_topics: Vec<usize>,
    /// Where each topic's centre is at the end of the drift, from where it was.
    shifts: Vec<Vec<f32>>,
    drift: f32,
}

impl Data {
    fn new(initial: usize, dims: usize, spread: f32, drift: f32) -> Data {
        let total = initial + STEPS * (initial / 5);
        let (mut rows, topics) = synthetic(total + QUERIES, dims);
        spread_lengths(&mut rows, dims, spread, &topics);
        let mut rng = Rng(0xD1B5_4A32_D192_ED03);
        let shifts = (0..1000).map(|_| (0..dims).map(|_| drift * rng.normal()).collect()).collect();
        let queries = rows.split_off(total * dims);
        let mut data = Data { dims, initial, total, rows, queries, query_topics: topics[total..].to_vec(), shifts, drift };
        let mut rows = std::mem::take(&mut data.rows);
        for (i, row) in rows.chunks_exact_mut(dims).enumerate() {
            data.move_on(row, topics[i], i);
        }
        data.rows = rows;
        data
    }

    /// The vector as it is when it arrives as the `at`th.
    fn move_on(&self, row: &mut [f32], topic: usize, at: usize) {
        if at < self.initial || self.drift == 0.0 {
            return;
        }
        let progress = (at - self.initial + 1) as f32 / (self.total - self.initial) as f32;
        let longer = 1.0 + self.drift * progress;
        row.iter_mut().zip(&self.shifts[topic]).for_each(|(x, s)| *x = (*x + progress * s) * longer);
    }

    fn row(&self, i: usize) -> &[f32] {
        &self.rows[i * self.dims..(i + 1) * self.dims]
    }

    /// Queries like the first `n` vectors: their places in the drift spread evenly over them.
    fn queries_at(&self, n: usize) -> Vec<Vec<f32>> {
        let rows = self.queries.chunks_exact(self.dims).zip(&self.query_topics).enumerate();
        rows.map(|(i, (q, &topic))| {
            let mut q = q.to_vec();
            self.move_on(&mut q, topic, i * n / QUERIES);
            q
        })
        .collect()
    }

    /// Each query's nearest among the first `n` vectors, every one compared.
    fn exact(&self, queries: &[Vec<f32>], n: usize) -> Vec<HashSet<u64>> {
        let threads = std::thread::available_parallelism().map_or(1, |t| t.get());
        let mut out = vec![HashSet::new(); queries.len()];
        let share = queries.len().div_ceil(threads);
        std::thread::scope(|scope| {
            for (out, queries) in out.chunks_mut(share).zip(queries.chunks(share)) {
                scope.spawn(move || {
                    for (out, q) in out.iter_mut().zip(queries) {
                        let mut scored: Vec<(f32, u64)> = (0..n).map(|i| (product(q, self.row(i)), i as u64)).collect();
                        scored.select_nth_unstable_by(K - 1, |a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
                        *out = scored[..K].iter().map(|&(_, key)| key).collect();
                    }
                });
            }
        });
        out
    }

    fn append(&self, ix: &mut Index, from: usize, to: usize) -> io::Result<()> {
        for start in (from..to).step_by(BATCH) {
            let docs: Vec<Doc> = (start..to.min(start + BATCH)).map(|i| Doc { key: i as u64, version: 1, passages: vec![], attrs: vec![], vectors: vec![(0, self.row(i).to_vec())] }).collect();
            ix.write(&docs.iter().map(Op::Put).collect::<Vec<_>>())?;
        }
        Ok(())
    }
}

/// In lanes, so that it is vectorized.
fn product(a: &[f32], b: &[f32]) -> f32 {
    let mut lanes = [0f32; 16];
    let (a, a_rest) = a.as_chunks::<16>();
    let (b, b_rest) = b.as_chunks::<16>();
    for (x, y) in a.iter().zip(b) {
        for i in 0..16 {
            lanes[i] += x[i] * y[i];
        }
    }
    lanes.iter().sum::<f32>() + a_rest.iter().zip(b_rest).map(|(x, y)| x * y).sum::<f32>()
}

struct Measured {
    recall: f64,
    mean: f64,
    p50: f64,
    p99: f64,
}

/// Recall and latency (ms): every query once to warm and score, then twice timed.
fn measure(ix: &Index, queries: &[Vec<f32>], exact: &[HashSet<u64>], nprobe: usize) -> Measured {
    let view = ix.view();
    let found: usize = queries.iter().zip(exact).map(|(q, want)| view.nearest(q, K, None, nprobe).iter().filter(|f| want.contains(&f.key)).count()).sum();
    let mut times = Vec::with_capacity(2 * queries.len());
    for q in queries.iter().chain(queries) {
        let t = Instant::now();
        std::hint::black_box(view.nearest(q, K, None, nprobe));
        times.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    times.sort_by(f64::total_cmp);
    Measured {
        recall: found as f64 / (K * queries.len()) as f64,
        mean: times.iter().sum::<f64>() / times.len() as f64,
        p50: times[times.len() / 2],
        p99: times[times.len() * 99 / 100],
    }
}

fn header() {
    println!("| State | Vectors | Write + flush s | Merge s | Vectors/s | Segments | Generations | Clusters | Recall@10 | p50 ms | p99 ms |");
    println!("|---|---|---|---|---|---|---|---|---|---|---|");
}

/// A row of the table: `added` vectors came in, in `write` seconds and `merge` more.
fn line(state: &str, ix: &Index, added: usize, write: f64, merge: f64, m: &Measured) {
    let s = ix.stats();
    let rate = if added == 0 { "—".to_string() } else { format!("{:.0}", added as f64 / (write + merge)) };
    println!(
        "| {state} | {} | {write:.3} | {merge:.3} | {rate} | {} | {} | {} | {:.4} | {:.3} | {:.3} |",
        s.passages, s.segments, s.vector_generations, s.vector_clusters, m.recall, m.p50, m.p99
    );
}

/// An index of the first `n` vectors built at once, and the seconds that took.
fn fresh(dir: &Path, data: &Data, n: usize) -> io::Result<(Index, f64)> {
    let mut ix = Index::open(dir, 1)?;
    ix.set_metric(Metric::Dot)?;
    let (passages, bytes) = (ix.flush_passages, ix.flush_bytes);
    // One flush of everything, so nothing is clustered twice.
    ix.flush_passages = usize::MAX;
    ix.flush_bytes = usize::MAX;
    let t = Instant::now();
    data.append(&mut ix, 0, n)?;
    ix.checkpoint()?;
    let took = t.elapsed().as_secs_f64();
    assert_eq!(ix.stats().segments, 1);
    // Then as it is by default, for what is appended.
    ix.flush_passages = passages;
    ix.flush_bytes = bytes;
    Ok((ix, took))
}

/// Merges everything into one segment; the seconds that took.
fn compact(ix: &mut Index) -> io::Result<f64> {
    let t = Instant::now();
    ix.start_merge(true);
    ix.wait_merge()?;
    assert_eq!(ix.stats().segments, 1);
    Ok(t.elapsed().as_secs_f64())
}

fn run(root: &Path, name: &str, data: &Data) -> io::Result<()> {
    println!("\n## {name}\n");
    header();
    let queries = data.queries_at(data.initial);
    let truth = data.exact(&queries, data.initial);
    let (mut ix, built) = fresh(&root.join("aged"), data, data.initial)?;
    line("initial build", &ix, data.initial, built, 0.0, &measure(&ix, &queries, &truth, 0));
    let (mut appending, mut merging) = (0.0, 0.0);
    let step = data.initial / 5;
    let mut sweeps = Vec::new();
    for i in 1..=STEPS {
        let n = data.initial + i * step;
        let t = Instant::now();
        data.append(&mut ix, n - step, n)?;
        ix.checkpoint()?;
        let write = t.elapsed().as_secs_f64();
        let t = Instant::now();
        ix.settle()?;
        let merge = t.elapsed().as_secs_f64();
        appending += write;
        merging += merge;
        let queries = data.queries_at(n);
        let truth = data.exact(&queries, n);
        let aged = measure(&ix, &queries, &truth, 0);
        line(&format!("{:.1}×", n as f64 / data.initial as f64), &ix, step, write, merge, &aged);
        if i + 1 < STEPS {
            continue;
        }
        // The last step before four times, and four times: a fork merged, so growth goes on as it was.
        let fork = root.join(format!("fork-{i}"));
        ix.fork(&fork)?;
        let mut merged = Index::open(&fork, 1)?;
        let took = compact(&mut merged)?;
        line("↳ merged into one", &merged, 0, 0.0, took, &measure(&merged, &queries, &truth, 0));
        let (rebuilt, built) = fresh(&root.join(format!("fresh-{i}")), data, n)?;
        line("↳ fresh rebuild", &rebuilt, n, built, 0.0, &measure(&rebuilt, &queries, &truth, 0));
        for nprobe in [8, 16, 32, 64, 128] {
            let (a, b) = (measure(&merged, &queries, &truth, nprobe), measure(&rebuilt, &queries, &truth, nprobe));
            sweeps.push(format!("| {n} | {nprobe} | {:.4} | {:.0} | {:.4} | {:.0} |", a.recall, 1000.0 / a.mean, b.recall, 1000.0 / b.mean));
        }
        if i == STEPS {
            let added = data.total - data.initial;
            println!("\nGrowth by {added} vectors: {appending:.3} s writing and flushing, {merging:.3} s waiting for merges, {:.0} vectors/s. Fresh rebuild of all {}: {built:.3} s.", added as f64 / (appending + merging), data.total);
        }
    }
    println!("\nMerged into one segment against a fresh rebuild, at fixed probes (queries/s from the mean latency):\n");
    println!("| Vectors | nprobe | Merged recall@10 | Merged queries/s | Fresh recall@10 | Fresh queries/s |");
    println!("|---|---|---|---|---|---|");
    sweeps.iter().for_each(|s| println!("{s}"));
    Ok(())
}

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let number = |i: usize, default: usize| args.get(i).map_or(default, |a| a.parse().expect("a whole number"));
    let (initial, dims) = (number(0, 50_000), number(1, 128));
    let spread: f32 = args.get(2).map_or(10.0, |s| s.parse().expect("a factor"));
    let drift: f32 = std::env::var("DRIFT").map_or(0.5, |d| d.parse().expect("a factor"));
    assert!(initial >= 5000, "at least 5000 vectors at first");
    println!("{initial} vectors at first, {dims} dimensions, lengths spread over {spread}×, dot product, k = {K}, {QUERIES} queries, {} CPUs", std::thread::available_parallelism().map_or(1, |n| n.get()));
    let root = std::env::temp_dir().join(format!("hinny-lsm-aging-{}", std::process::id()));
    for (name, drift) in [("same", 0.0), ("drift", drift)] {
        std::fs::create_dir_all(&root)?;
        let done = run(&root, name, &Data::new(initial, dims, spread, drift));
        std::fs::remove_dir_all(&root)?;
        done?;
    }
    Ok(())
}
