//! Which centroids a search measures, when there are thousands.
//!
//! A search ranks every centroid before it probes the nearest few. With √n of them that is little
//! beside the codes it then scans, up to a point: at 4,096 centroids of 256 dimensions it is as
//! long as scanning sixty lists, and it grows with the number of lists while the number probed
//! hardly does. So past `ROUTED` centroids they are an index of their own: in groups, about the
//! square root of their number, by k-means over the centroids themselves, each with a 1-bit code
//! of what is left of it from its group's centre, as vectors have from theirs. A search estimates
//! every centroid's distance from its code, 32 at a time, in a fraction of what measuring them
//! takes, and measures the ones that seem nearest, twice as many as it is about to probe. Then it
//! measures every other one whose code says it may be nearer than the last it would probe, as a
//! search of vectors reads those their codes can't rule out. So how many are measured is up to
//! the data: of 4,096 centroids for 32 lists, about 170 at 768 dimensions, 310 at 384 and 690 of
//! GloVe's at 200, with the whole of the bound. As it goes on it measures more, all of them in
//! the end, so a search that has to reach every list still does.
//!
//! Rules that measured a fixed number were worse: the centroids of the nearest groups alone, a
//! sixteenth of them, without codes, found 0.51 of GloVe's ten nearest with 32 lists probed, where
//! measuring all finds 0.692; four for each list probed, by their codes, lost 0.001 there, and up
//! to 0.03 at 64 and 128 dimensions, whose codes say less.
//!
//! What can be missed is a near centroid whose code says it is far (`SLACK`). Probe budgets are
//! calibrated through the same order (`vector::calibrate`), so what that costs is in them.
//!
//! All of it is made from the centroids alone, when a search first wants it, and kept in memory:
//! nothing is stored, and segments of one generation, which have the same centroids, share it
//! (`Segment::router`).

use crate::vector::{Blocked, Pre, QueryCode, encode, kmeans, nearest_all};

/// The most centroids a search measures all of.
pub const ROUTED: usize = 2048;
/// How many centroids are measured for each one put in order, before their codes' bounds say which
/// others have to be.
const OVER: usize = 2;
/// How much of `QueryCode`'s error bound is allowed a centroid: 1.8 of its 3 standard deviations. A
/// list passed over is seldom a neighbour missed: with all of the bound, recall was what it is
/// measuring every centroid, and with this at most 0.0015 less (and up to 0.0006 more), for up to
/// a third less time (`examples/router_bench.rs`).
const SLACK: f32 = 0.6;
/// A search that would measure more than 1 in this many to begin with measures all, and reads no
/// codes.
const MEASURE_ALL: usize = 4;

/// Centroids in groups, with their codes.
#[derive(Debug)]
pub struct Router {
    padded: usize,
    /// Each group's centre, `padded` floats.
    centres: Vec<f32>,
    /// The centroids of group g are `lists[offsets[g]..offsets[g + 1]]`; their codes are in the
    /// group's blocks, and `pre` is in this order.
    offsets: Vec<u32>,
    lists: Vec<u32>,
    pre: Vec<Pre>,
    blocked: Blocked,
}

impl Router {
    /// Of `centroids` (`padded` floats each), or none if a search may as well measure all.
    pub fn new(centroids: &[f32], padded: usize) -> Option<Router> {
        let n = centroids.len() / padded;
        (n > ROUTED).then(|| Router::grouping(centroids, padded))
    }

    fn grouping(centroids: &[f32], padded: usize) -> Router {
        let n = centroids.len() / padded;
        let centres = kmeans(centroids, padded, (n as f64).sqrt().ceil() as usize, 0x51AB_1E5E);
        let of = nearest_all(centroids, &centres, padded);
        let mut offsets = vec![0u32; centres.len() / padded + 1];
        of.iter().for_each(|&g| offsets[g + 1] += 1);
        (1..offsets.len()).for_each(|g| offsets[g] += offsets[g - 1]);
        let mut lists: Vec<u32> = (0..n as u32).collect();
        lists.sort_by_key(|&c| of[c as usize]);
        let words = padded / 64;
        let mut codes = vec![0u64; n * words];
        let pre = lists
            .iter()
            .zip(codes.chunks_exact_mut(words))
            .map(|(&c, code)| {
                let (c, g) = (c as usize, of[c as usize]);
                Pre::of(encode(&centroids[c * padded..(c + 1) * padded], &centres[g * padded..(g + 1) * padded], code), code)
            })
            .collect();
        let blocked = Blocked::new(&codes, &offsets, words);
        Router { padded, centres, offsets, lists, pre, blocked }
    }

    pub fn groups(&self) -> usize {
        self.offsets.len() - 1
    }

    fn centre(&self, g: usize) -> &[f32] {
        &self.centres[g * self.padded..(g + 1) * self.padded]
    }

    /// `each(centroid, squared distance from the query, the least it can be)` for every one, as its
    /// code says.
    fn estimate(&self, from: &[f32], mut each: impl FnMut(usize, f32, f32)) {
        let mut code: Option<QueryCode> = None;
        let mut weighted = [0u32; 32];
        for g in 0..self.groups() {
            let code = match &mut code {
                Some(code) => {
                    code.set(from, self.centre(g));
                    code
                }
                none => none.insert(QueryCode::new(from, self.centre(g))),
            };
            let range = self.offsets[g] as usize..self.offsets[g + 1] as usize;
            let blocks = &self.blocked.bytes[self.blocked.starts[g] as usize * self.blocked.block..];
            for ((lists, pre), block) in self.lists[range.clone()].chunks(32).zip(self.pre[range].chunks(32)).zip(blocks.chunks_exact(self.blocked.block)) {
                code.weighted_block(block, &mut weighted);
                for ((&c, pre), &sum) in lists.iter().zip(pre).zip(&weighted) {
                    let (d2, least) = code.estimate_weighted(sum, pre);
                    each(c as usize, d2, d2 - SLACK * (d2 - least));
                }
            }
        }
    }

    /// The bytes it takes.
    pub fn size(&self) -> usize {
        (self.centres.len() + self.offsets.len() + self.lists.len() + self.blocked.starts.len()) * 4 + self.pre.len() * std::mem::size_of::<Pre>() + self.blocked.bytes.len()
    }
}

/// (By key, then by number: one order, however it is arrived at.)
fn nearer(a: &(f32, usize), b: &(f32, usize)) -> std::cmp::Ordering {
    a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))
}

/// What a search orders centroids by, the least first.
pub(crate) trait Keys {
    /// A centroid's key, measured.
    fn key(&self, c: usize) -> f32;
    /// What the key is at this squared distance from what the search is ordered by (`Order::new`).
    fn at_distance(&self, c: usize, d2: f32) -> f32;
}

/// The centroids in the order a search probes them, put in order only as far as it goes: a search
/// probes a few of thousands, and sorting all of them was a third of its time (a million vectors,
/// 1,400 centroids: 0.134 → 0.095 ms). So the nearest stretch is picked out and sorted, and the
/// next only if the search gets there.
pub(crate) struct Order<K> {
    clusters: usize,
    keys: K,
    /// (Key, centroid) of those measured, the first `sorted` in their order.
    measured: Vec<(f32, usize)>,
    sorted: usize,
    /// (Estimated key, the least it can be, centroid) of the rest.
    estimated: Vec<(f32, f32, usize)>,
}

impl<K: Keys> Order<K> {
    /// Of `clusters` centroids, for a search that means to probe `budget`: measured all, or with a
    /// router and few enough to probe, as they are wanted. `from` is what centroids are near to:
    /// the query, rotated (by dot product, at length 1).
    pub(crate) fn new(clusters: usize, router: Option<&Router>, budget: usize, from: &[f32], keys: K) -> Order<K> {
        let (mut measured, mut estimated) = (Vec::new(), Vec::new());
        match router.filter(|_| OVER * ahead(budget.min(clusters)) <= clusters / MEASURE_ALL) {
            None => measured.extend((0..clusters).map(|c| (keys.key(c), c))),
            Some(router) => {
                estimated.reserve_exact(clusters);
                router.estimate(from, |c, d2, least| estimated.push((keys.at_distance(c, d2), keys.at_distance(c, least), c)));
            }
        }
        Order { clusters, keys, measured, sorted: 0, estimated }
    }

    /// The centroid to probe after `probed` others (asked for in turn), by a search that means to
    /// probe `budget`.
    #[inline]
    pub(crate) fn at(&mut self, probed: usize, budget: usize) -> (f32, usize) {
        if probed == self.sorted {
            self.further(budget);
        }
        self.measured[probed]
    }

    fn further(&mut self, budget: usize) {
        let left = self.clusters - self.sorted;
        let stretch = if self.estimated.is_empty() { (2 * budget.min(self.clusters)).max(32) } else { ahead(budget.min(self.clusters)) }.max(self.sorted).min(left);
        if !self.estimated.is_empty() {
            // Those that seem nearest, and then all that can be nearer than the last of as many.
            let more = (self.sorted + OVER * stretch).saturating_sub(self.measured.len()).min(self.estimated.len());
            if more < self.estimated.len() {
                self.estimated.select_nth_unstable_by(more, |a, b| a.0.total_cmp(&b.0).then(a.2.cmp(&b.2)));
            }
            let keys = &self.keys;
            self.measured.extend(self.estimated.drain(..more).map(|(_, _, c)| (keys.key(c), c)));
            let last = self.measured[self.sorted..].select_nth_unstable_by(stretch - 1, nearer).1.0;
            let measured = &mut self.measured;
            self.estimated.retain(|&(_, least, c)| {
                let far = least > last;
                if !far {
                    measured.push((keys.key(c), c));
                }
                far
            });
        }
        let rest = &mut self.measured[self.sorted..];
        if stretch < rest.len() {
            rest.select_nth_unstable_by(stretch - 1, nearer);
        }
        rest[..stretch].sort_unstable_by(nearer);
        self.sorted += stretch;
    }
}

/// How many centroids are put in order at first where that takes measuring them: no more than a
/// search that ends at its budget asks for, which is one past it.
fn ahead(budget: usize) -> usize {
    budget.saturating_add(1).max(32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vector::dist2;

    /// By squared distance.
    struct Near<'a>(&'a [f32], &'a [f32]);
    impl Keys for Near<'_> {
        fn key(&self, c: usize) -> f32 {
            dist2(self.0, &self.1[c * self.0.len()..(c + 1) * self.0.len()])
        }
        fn at_distance(&self, _: usize, d2: f32) -> f32 {
            d2
        }
    }

    /// Centroids like a clustering's: around topics of their own.
    fn centroids(n: usize, p: usize) -> Vec<f32> {
        let mut s = 0x9E37_79B9_7F4A_7C15u64;
        let mut rnd = move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s % 20_001) as f32 / 10_000.0 - 1.0
        };
        let topics: Vec<f32> = (0..50 * p).map(|_| rnd()).collect();
        (0..n * p).map(|i| topics[i / p % 50 * p + i % p] + 0.8 * rnd()).collect()
    }

    #[test]
    fn few_centroids_have_no_groups_and_every_centroid_is_in_one() {
        let p = 64;
        assert!(Router::new(&centroids(ROUTED, p), p).is_none());
        let r = Router::new(&centroids(ROUTED + 1, p), p).expect("past the most that are all measured");
        let mut all: Vec<u32> = (0..r.groups()).flat_map(|g| r.lists[r.offsets[g] as usize..r.offsets[g + 1] as usize].iter().copied()).collect();
        all.sort_unstable();
        assert_eq!(all, (0..=ROUTED as u32).collect::<Vec<_>>());
    }

    /// Without groups the order is the sorted one. With them every centroid comes once, and the
    /// nearest ones nearly all where they should, whatever the budget.
    #[test]
    fn orders_are_whole_and_begin_with_the_nearest() {
        let (p, n) = (64, 3000);
        let cents = centroids(n, p);
        let router = Router::new(&cents, p);
        for (turn, budget) in [(0, 1), (7, 24), (100, 200), (2999, n)] {
            let q: Vec<f32> = cents[turn * p..(turn + 1) * p].iter().zip(&cents[(turn + 1) % n * p..]).map(|(a, b)| 0.7 * a + 0.3 * b).collect();
            let mut want: Vec<(f32, usize)> = (0..n).map(|c| (Near(&q, &cents).key(c), c)).collect();
            want.sort_by(nearer);
            for router in [None, router.as_ref()] {
                let mut order = Order::new(n, router, budget, &q, Near(&q, &cents));
                let got: Vec<(f32, usize)> = (0..n).map(|i| order.at(i, budget)).collect();
                if router.is_none() {
                    assert_eq!(got, want, "budget {budget}");
                    continue;
                }
                let mut whole: Vec<usize> = got.iter().map(|g| g.1).collect();
                whole.sort_unstable();
                assert_eq!(whole, (0..n).collect::<Vec<_>>(), "budget {budget}");
                let found = got[..budget].iter().filter(|g| want[..budget].contains(g)).count();
                assert!(found * 100 >= budget * 99, "{found} of the {budget} nearest");
            }
        }
    }
}
