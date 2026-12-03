//! Searches over thousands of lists, with every centroid measured and through groups of them
//! (`hinny::router`).
//!
//!   cargo run --release -p hinny --example router_bench -- npy FILE.npy QUERIES.npy LISTS[,LISTS…] [METRIC]
//!   cargo run --release -p hinny --example router_bench -- synthetic N DIMS LISTS[,LISTS…] [METRIC]
//!
//! The lists are of centroids picked from the vectors, so there can be as many as asked for
//! (training 65,536 takes 2.6 million vectors). Prints how long making the groups takes and their
//! memory, and at fixed numbers of lists probed: recall@10, the median and 99th percentile of a
//! search (every query the best of its rounds, both ways in turns) and the codes scored.

use std::time::Instant;

use hinny::Metric;
use hinny::rotation::width;
use hinny::router::Router;
use hinny::vector::{self, Blocked, Budgets, Generation, Nearest, Rotation, Rows, VectorRef, View};

#[allow(dead_code)]
#[path = "support/clustered.rs"]
mod clustered;
#[path = "support/npy.rs"]
mod npy;

const K: usize = 10;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let (mut data, mut queries, dims, lists, metric) = match args[..] {
        ["npy", file, queries, lists, ref metric @ ..] => {
            let ((data, dims), (queries, qd)) = (npy::read_npy(file), npy::read_npy(queries));
            assert_eq!(dims, qd, "queries of another dimension");
            (data, queries, dims, lists, metric)
        }
        ["synthetic", n, dims, lists, ref metric @ ..] => {
            let (n, dims): (usize, usize) = (n.parse().expect("N"), dims.parse().expect("DIMS"));
            let (mut data, _) = clustered::synthetic(n + 300, dims);
            let queries = data.split_off(n * dims);
            (data, queries, dims, lists, metric)
        }
        _ => panic!("usage: router_bench npy FILE QUERIES LISTS [METRIC] | synthetic N DIMS LISTS [METRIC]"),
    };
    let metric = metric.first().map_or(Metric::Cosine, |m| Metric::from_name(m).expect("a metric: cosine, euclidean or dot"));
    queries.truncate(300 * dims);
    for v in data.chunks_exact_mut(dims).chain(queries.chunks_exact_mut(dims)) {
        assert!(metric.prepare(v), "a vector the metric can't compare");
    }
    let (n, m, p) = (data.len() / dims, queries.len() / dims, width(dims));
    let seed = 0x5EED_F0F0 ^ dims as u64;
    let rotation = Rotation::new(dims, seed);
    let halves = vector::to_f16(&data);
    let refs: Vec<(u32, VectorRef)> = halves.chunks_exact(dims).enumerate().map(|(i, v)| (i as u32, VectorRef::F16(v))).collect();
    let exact: Vec<Vec<u64>> = queries
        .chunks_exact(dims)
        .map(|q| {
            let mut top = Nearest::new(K);
            data.chunks_exact(dims).enumerate().for_each(|(i, v)| top.offer(if metric == Metric::Dot { -vector::dot(q, v) } else { vector::dist2(q, v) }, i as u64));
            top.into_sorted().into_iter().map(|(_, id)| id).collect()
        })
        .collect();
    println!("{n} vectors × {dims} dimensions, {} ({m} queries)", metric.name());
    for lists in lists.split(',').map(|l| l.parse::<usize>().expect("LISTS")) {
        assert!(lists >= 2 && lists <= n, "{lists} lists of {n} vectors");
        // Evenly spaced vectors (the files are in random order), of length 1 for dot product, whose
        // lists are of directions.
        let centroids: Vec<f32> = (0..lists)
            .flat_map(|i| {
                let mut v = data[i * n / lists * dims..][..dims].to_vec();
                if metric == Metric::Dot {
                    vector::normalize(&mut v);
                }
                rotation.apply(&v)
            })
            .collect();
        let generation = Generation { id: 1, trained_on: n as u32, nprobe: 64, budgets: Budgets::default(), padded: p, centroids: &centroids };
        let built = vector::build(&refs, dims, seed, 1, Some(generation), None, n, metric);
        assert_eq!(built.radius.len(), lists);
        let blocked = Blocked::new(&built.codes, &built.offsets, p / 64);
        let mut rows = vec![u32::MAX; n];
        built.docs.iter().enumerate().for_each(|(j, &d)| rows[d as usize] = j as u32);
        let full: Vec<u16> = built.docs.iter().flat_map(|&d| halves[d as usize * dims..][..dims].iter().copied()).collect();
        let view = View {
            rotation: &rotation,
            centroids: &built.centroids,
            radius: &built.radius,
            offsets: &built.offsets,
            docs: &built.docs,
            pre: &built.pre,
            blocks: &blocked.bytes,
            starts: &blocked.starts,
            block: blocked.block,
            rows: &rows,
            by_code: true,
            full: Rows::F16(&full),
            nprobe: built.nprobe as usize,
            budgets: built.budgets,
            metric,
            along: &built.along,
            longest: &built.longest,
            list_spans: &built.list_spans,
            block_spans: &built.block_spans,
            summaries: built.summaries.as_ref(),
        };
        let t = Instant::now();
        let router = Router::new(&built.centroids, p);
        let made = t.elapsed().as_secs_f64() * 1e3;
        match &router {
            Some(r) => println!("\n{lists} lists in {} groups, made in {made:.1} ms, {:.1} MB", r.groups(), r.size() as f64 / 1e6),
            None => println!("\n{lists} lists: no groups"),
        }
        for nprobe in [8usize, 32, 128, 512].into_iter().filter(|&b| b < lists) {
            let mut times = vec![vec![f64::MAX; m]; 2];
            let (mut found, mut scored) = ([0usize; 2], [0usize; 2]);
            for round in 0..9 {
                for (i, q) in queries.chunks_exact(dims).enumerate() {
                    for turn in 0..2 {
                        let way = (round + turn) % 2;
                        let mut top = Nearest::new(K);
                        let t = Instant::now();
                        view.search_routed(q, if way == 0 { None } else { router.as_ref() }, &mut top, nprobe);
                        times[way][i] = times[way][i].min(t.elapsed().as_secs_f64() * 1e6);
                        if round == 0 {
                            scored[way] += top.estimated;
                            found[way] += top.into_sorted().iter().filter(|(_, id)| exact[i].contains(id)).count();
                        }
                    }
                }
            }
            for (way, name) in ["every centroid", "by groups"].into_iter().enumerate() {
                times[way].sort_by(f64::total_cmp);
                println!(
                    "nprobe {nprobe:>3}, {name:<14}: recall@10 {:.4}  p50 {:>7.1} µs  p99 {:>7.1} µs  codes scored {:>6}",
                    found[way] as f64 / (m * K) as f64,
                    times[way][m / 2],
                    times[way][m * 99 / 100],
                    scored[way] / m
                );
            }
        }
    }
}
