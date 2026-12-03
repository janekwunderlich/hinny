//! What a dot-product search knows of a whole list before it scans it: how much a product in it can
//! be at most, in units of the score, from a few numbers a list.
//!
//! **A first bound, for every list**, from the one product a search takes of it anyway, ⟨q, c⟩
//! (`Approach`): the most of λ⟨q, c⟩ in the list, and the length of the query's part across the
//! centroid times the longest rest (`vector::Span`). It orders lists, rules them out and says when
//! none that are left can hold a result, without reading their centroids again.
//!
//! **A second, for the lists that one lets through** (`Summaries`). The first takes the rest of some
//! vector to point wherever the query's part does. The rests of a list that holds a few topics don't
//! point anywhere: they lie near the few directions between those topics. So a list keeps up to
//! `MAX_AXES` of them, u₁…uₘ, the interval [minⱼ, maxⱼ] its rests span along each, and the length of
//! the longest remainder across them all:
//!
//!   ⟨q, x⟩ ≤ λ's part + Σⱼ max(minⱼ⟨q', uⱼ⟩, maxⱼ⟨q', uⱼ⟩) + ‖q''‖ · radius
//!
//! where q' is the query's part across the centroid and q'' = q' − Σⱼ⟨q', uⱼ⟩uⱼ.
//!
//! **Axes are bytes, and the bound is of the bytes.** At four f32 axes a list, 256 dimensions are 13
//! bytes a vector; as i8 they are 3, and only lists that gain by them keep any. Rounded, axes are no
//! longer quite of length 1 nor quite at right angles to each other, and the bound doesn't need them to
//! be: a rest is r = Σⱼ aⱼuⱼ + s with the aⱼ that leave the least (solved for, in f64, with the axes' own
//! products), so s is across every axis as kept, and ⟨q', r⟩ = Σⱼ aⱼ⟨q', uⱼ⟩ + ⟨q', s⟩ with ⟨q', s⟩ = ⟨q' − Σⱼ bⱼuⱼ, s⟩ for any bⱼ at all.
//! What is left is the rounding of f32 sums, which `vector::ROUNDING` allows for, as in every other
//! bound of a product.

use rayon::prelude::*;

use crate::vector::{Span, dot};

/// The most axes a list keeps.
pub const MAX_AXES: usize = 4;
/// A list of fewer vectors keeps none: it is scanned in about the time they take to rule it out.
const MIN_LIST: usize = 32;
/// The most bytes of axes a list keeps for each of its vectors. (So a small segment of a large
/// generation, with a few vectors in each list, keeps none, and a merge of many gives them theirs.)
const BYTES_A_VECTOR: usize = 4;
/// The vectors a list's axes are found from: those with the longest rests.
const TRAINED_ON: usize = 1024;
/// Axes are kept by a list whose longest rest they leave at most this much of, and as many as do all
/// but `SPARED` of what `MAX_AXES` would.
const WORTH: f32 = 0.9;
const SPARED: f32 = 0.1;
/// A list's axes are asked about when this many of its blocks would be scored otherwise: an answer
/// costs what the tables and a block of codes do (190 ns against 240 and 30, at 256 dimensions on an
/// M5 Pro), so with one left it has to rule out nearly every list it is asked of, and doesn't.
pub const WORTH_ASKING: usize = 2;
/// Rounds of subspace iteration, from the longest rests at right angles to each other.
const ROUNDS: usize = 3;

/// One axis of a list: what its bytes are multiplied by, and the least and the greatest of it in any
/// of the list's rests.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Axis {
    pub scale: f32,
    pub min: f32,
    pub max: f32,
}

/// What a segment keeps of each of its dot-product lists besides their spans.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Summaries {
    /// List c's axes are `starts[c]..starts[c + 1]`.
    pub starts: Vec<u32>,
    pub axes: Vec<Axis>,
    /// Each axis' direction: a byte a (rotated, padded) dimension.
    pub directions: Vec<i8>,
    /// Per list, the longest of what its axes leave of a rest (0 for a list without axes).
    pub radius: Vec<f32>,
    /// Per list, its centroid's squared length.
    pub centroid_sq: Vec<f32>,
}

/// `Summaries` as a search reads them, from a build or a file (all empty: a segment from before they
/// were kept).
#[derive(Clone, Copy, Debug, Default)]
pub struct SummariesRef<'a> {
    pub starts: &'a [u32],
    pub axes: &'a [Axis],
    pub directions: &'a [i8],
    pub radius: &'a [f32],
    pub centroid_sq: &'a [f32],
}

impl SummariesRef<'_> {
    /// Whether list `c` has axes.
    #[inline]
    pub fn has_axes(&self, c: usize) -> bool {
        self.starts.get(c + 1).is_some_and(|&end| end > self.starts[c])
    }

    /// What list `c`'s rests would come to at most if its axes held nothing of the query's part across
    /// the centroid, which is `across` long (none, if it has none). A list that reaches with this isn't
    /// worth asking about. (That is a guess at what asking is worth, never a bound.)
    #[inline]
    pub fn at_best(&self, c: usize, across: f32) -> Option<f32> {
        self.has_axes(c).then(|| across * self.radius[c])
    }
}

/// A list's vectors, as `Summaries::build` reads them: rotated.
pub struct Lists<'a> {
    pub centroids: &'a [f32],
    pub padded: usize,
    pub offsets: &'a [u32],
    /// Per vector in the lists' order, its share of the centroid and its rest's length.
    pub along: &'a [f32],
    pub rest: &'a (dyn Fn(usize) -> f32 + Sync),
    /// The vector at a place, rotated.
    pub rotated: &'a (dyn Fn(usize) -> Vec<f32> + Sync),
}

impl Summaries {
    pub fn as_ref(&self) -> SummariesRef<'_> {
        SummariesRef { starts: &self.starts, axes: &self.axes, directions: &self.directions, radius: &self.radius, centroid_sq: &self.centroid_sq }
    }

    /// Bytes they take in a segment.
    pub fn bytes(&self) -> usize {
        (self.starts.len() + self.radius.len() + self.centroid_sq.len()) * 4 + size_of_val(&self.axes[..]) + self.directions.len()
    }

    /// Of `lists`, with up to `most` axes each. The same for the same vectors, however many threads
    /// work them out.
    pub fn build(lists: &Lists<'_>, most: usize) -> Summaries {
        let p = lists.padded;
        let each: Vec<(Vec<Axis>, Vec<i8>, f32)> = (0..lists.offsets.len() - 1).into_par_iter().map(|c| summarize(lists, c, most)).collect();
        let mut out = Summaries { starts: vec![0], centroid_sq: lists.centroids.chunks_exact(p).map(|c| dot(c, c)).collect(), ..Summaries::default() };
        for (axes, directions, radius) in each {
            out.axes.extend(axes);
            out.directions.extend(directions);
            out.radius.push(radius);
            out.starts.push(out.axes.len() as u32);
        }
        out
    }
}

/// One list's axes, their directions, and its radius across them.
fn summarize(lists: &Lists<'_>, c: usize, most: usize) -> (Vec<Axis>, Vec<i8>, f32) {
    let none = (Vec::new(), Vec::new(), 0.0);
    let p = lists.padded;
    let list = lists.offsets[c] as usize..lists.offsets[c + 1] as usize;
    let n = list.len();
    let most = most.min(MAX_AXES).min(n * BYTES_A_VECTOR / (p + size_of::<Axis>()));
    let longest = list.clone().map(|j| (lists.rest)(j)).fold(0f32, f32::max);
    if n < MIN_LIST || most == 0 || !(longest > 0.0 && longest.is_finite()) {
        return none;
    }
    let centroid = &lists.centroids[c * p..(c + 1) * p];
    let rest = |j: usize| -> Vec<f32> {
        let mut r = (lists.rotated)(j);
        r.iter_mut().zip(centroid).for_each(|(x, &c)| *x -= lists.along[j] * c);
        r
    };
    let mut sample: Vec<usize> = list.clone().collect();
    if n > TRAINED_ON {
        sample.sort_unstable_by(|&i, &j| (lists.rest)(j).total_cmp(&(lists.rest)(i)).then(i.cmp(&j)));
        sample.truncate(TRAINED_ON);
    }
    // (At a size f32 can square.)
    let mut rests: Vec<f32> = sample.into_iter().flat_map(rest).collect();
    rests.iter_mut().for_each(|x| *x /= longest);
    let axes = principal(&rests, p, most);
    drop(rests);
    if axes.is_empty() {
        return none;
    }
    let Some(all) = Kept::new(&axes, p) else { return none };
    let lefts = all.measure(list.clone().map(rest)).1;
    // The fewest that leave about as little as all of them do, if that is enough less than nothing
    // would: the rests of a list of one topic point everywhere, and no few directions hold them.
    let least = lefts.last().copied().unwrap_or(f32::INFINITY);
    if least.is_nan() || least > WORTH * longest {
        return none;
    }
    let enough = 1 + lefts.iter().position(|&l| l <= longest - (1.0 - SPARED) * (longest - least)).unwrap_or(lefts.len() - 1);
    let Some(kept) = (if enough == lefts.len() { Some(all) } else { Kept::new(&axes[..enough * p], p) }) else { return none };
    let (spans, lefts) = kept.measure(list.map(rest));
    let radius = lefts.last().copied().unwrap_or(f32::INFINITY);
    let finite = radius.is_finite() && spans.iter().all(|s| s.scale.is_finite() && s.min.is_finite() && s.max.is_finite());
    if finite { (spans, kept.directions, radius) } else { none }
}

/// Axes as they are kept: what they are for every number worked out from them.
struct Kept {
    scales: Vec<f32>,
    directions: Vec<i8>,
    /// Decoded again.
    axes: Vec<f32>,
    /// The inverse of their products with each other.
    inverse: Vec<f64>,
}

impl Kept {
    fn new(axes: &[f32], p: usize) -> Option<Kept> {
        let scales: Vec<f32> = axes.chunks_exact(p).map(|u| u.iter().fold(0f32, |most, x| most.max(x.abs())) / 127.0).collect();
        let directions: Vec<i8> = axes.chunks_exact(p).zip(&scales).flat_map(|(u, &scale)| u.iter().map(move |x| (x / scale).round() as i8)).collect();
        let mut kept = vec![0f32; axes.len()];
        for ((kept, direction), &scale) in kept.chunks_exact_mut(p).zip(directions.chunks_exact(p)).zip(&scales) {
            decode(direction, scale, kept);
        }
        let inverse = inverse_products(&kept, p)?;
        Some(Kept { scales, directions, axes: kept, inverse })
    }

    /// The least and the greatest of each axis in any of `rests`, and the longest that the first of
    /// them, the first two and so on leave (about: the shares are those of all of them. Of all, exactly).
    fn measure(&self, rests: impl Iterator<Item = Vec<f32>>) -> (Vec<Axis>, Vec<f32>) {
        let m = self.scales.len();
        let p = self.axes.len() / m;
        let mut spans: Vec<Axis> = self.scales.iter().map(|&scale| Axis { scale, min: f32::INFINITY, max: f32::NEG_INFINITY }).collect();
        let mut lefts = vec![0f32; m];
        for mut r in rests {
            let products: Vec<f64> = self.axes.chunks_exact(p).map(|u| dot64(u, &r)).collect();
            for (i, ((span, left), u)) in spans.iter_mut().zip(&mut lefts).zip(self.axes.chunks_exact(p)).enumerate() {
                let share = (0..m).map(|k| self.inverse[i * m + k] * products[k]).sum::<f64>() as f32;
                (span.min, span.max) = (span.min.min(share), span.max.max(share));
                r.iter_mut().zip(u).for_each(|(x, &u)| *x -= share * u);
                let length = dot(&r, &r).sqrt();
                // (A length f32 can't hold is no bound: it stays.)
                *left = if length.is_nan() { f32::INFINITY } else { left.max(length) };
            }
        }
        (spans, lefts)
    }
}

/// Up to `most` directions at right angles to each other that hold the most of `rests` (rows of `p`):
/// subspace iteration, from the longest row and then the longest across those taken.
fn principal(rests: &[f32], p: usize, most: usize) -> Vec<f32> {
    let mut axes: Vec<f32> = Vec::with_capacity(most * p);
    let mut left: Vec<f32> = rests.chunks_exact(p).map(|r| dot(r, r)).collect();
    for _ in 0..most {
        let (at, _) = left.iter().enumerate().fold((0, f32::MIN), |best, (i, &l)| if l > best.1 { (i, l) } else { best });
        if !add_across(&mut axes, &rests[at * p..(at + 1) * p], p) {
            break;
        }
        let taken = &axes[axes.len() - p..];
        for (left, r) in left.iter_mut().zip(rests.chunks_exact(p)) {
            *left -= dot(r, taken).powi(2);
        }
    }
    for _ in 0..ROUNDS {
        let mut next = vec![0f32; axes.len()];
        for r in rests.chunks_exact(p) {
            for (next, u) in next.chunks_exact_mut(p).zip(axes.chunks_exact(p)) {
                let share = dot(r, u);
                next.iter_mut().zip(r).for_each(|(x, &r)| *x += share * r);
            }
        }
        axes.clear();
        for u in next.chunks_exact(p) {
            add_across(&mut axes, u, p);
        }
    }
    axes
}

/// Adds `v` to `axes` (of length 1, at right angles), less what they hold of it and at length 1; not
/// one that they hold all but nothing of. Twice across them: once leaves what rounding did.
fn add_across(axes: &mut Vec<f32>, v: &[f32], p: usize) -> bool {
    let whole = dot(v, v).sqrt();
    let mut v = v.to_vec();
    for _ in 0..2 {
        for u in axes.chunks_exact(p) {
            let share = dot(&v, u);
            v.iter_mut().zip(u).for_each(|(x, &u)| *x -= share * u);
        }
    }
    let length = dot(&v, &v).sqrt();
    if length.is_nan() || length <= 1e-4 * whole {
        return false;
    }
    axes.extend(v.iter().map(|x| x / length));
    true
}

/// The inverse of the products of `axes` with each other (none, if they are not apart): Gauss–Jordan,
/// of a matrix that is nearly the identity.
fn inverse_products(axes: &[f32], p: usize) -> Option<Vec<f64>> {
    let m = axes.len() / p;
    let row = |i: usize| &axes[i * p..(i + 1) * p];
    let mut a: Vec<f64> = (0..m * m).map(|at| dot64(row(at / m), row(at % m))).collect();
    let mut inverse: Vec<f64> = (0..m * m).map(|at| (at / m == at % m) as u8 as f64).collect();
    for i in 0..m {
        let pivot = a[i * m + i];
        if pivot.is_nan() || pivot <= 0.5 {
            return None;
        }
        for k in 0..m {
            a[i * m + k] /= pivot;
            inverse[i * m + k] /= pivot;
        }
        for other in (0..m).filter(|&o| o != i) {
            let by = a[other * m + i];
            for k in 0..m {
                a[other * m + k] -= by * a[i * m + k];
                inverse[other * m + k] -= by * inverse[i * m + k];
            }
        }
    }
    Some(inverse)
}

fn dot64(a: &[f32], b: &[f32]) -> f64 {
    let mut sums = [0f64; 8];
    for (a, b) in a.chunks_exact(8).zip(b.chunks_exact(8)) {
        for i in 0..8 {
            sums[i] += a[i] as f64 * b[i] as f64;
        }
    }
    sums.iter().sum()
}

#[inline]
fn decode(direction: &[i8], scale: f32, out: &mut [f32]) {
    out.iter_mut().zip(direction).for_each(|(x, &d)| *x = scale * d as f32);
}

// MARK: Searching

/// A query against one list, from its product with the centroid alone.
#[derive(Clone, Copy, Debug)]
pub struct Approach {
    /// ⟨q, c⟩, and the centroid's squared length.
    pub product: f32,
    pub centroid_sq: f32,
    /// The most the length of the query's part across the centroid can be.
    pub across: f32,
}

/// ‖q'‖² = ‖q‖² − ⟨q, c⟩² / ‖c‖² is off by what rounding did to the two, which is a share of ‖q‖², not
/// of what is left: this much of it is added. (`vector::ROUNDING`'s share. That it is enough is tested
/// with the bounds, `no_product_is_over_what_its_list_can_hold`.)
const CANCELLED: f32 = crate::vector::ROUNDING;

impl Approach {
    /// `qq`: the query's squared length.
    #[inline]
    pub fn new(product: f32, centroid_sq: f32, qq: f32) -> Approach {
        if centroid_sq > 0.0 {
            let along = product * product / centroid_sq;
            Approach { product, centroid_sq, across: ((qq - along).max(0.0) + CANCELLED * qq).sqrt() }
        } else {
            Approach { product, centroid_sq, across: qq.sqrt() }
        }
    }

    /// The length of the query's part along the centroid.
    #[inline]
    pub fn reach(&self) -> f32 {
        if self.centroid_sq > 0.0 { self.product.abs() / self.centroid_sq.sqrt() } else { 0.0 }
    }

    /// The multiple of the centroid that is the query's part along it.
    #[inline]
    pub fn times(&self) -> f32 {
        if self.centroid_sq > 0.0 { self.product / self.centroid_sq } else { 0.0 }
    }
}

/// What lists are probed in the order of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Route {
    /// How near the query's direction a list is, times its longest vector.
    Promise,
    /// The most a product in it can be.
    Upper,
    /// The most λ⟨q, c⟩ in it, and this many standard deviations of what its longest rest comes to
    /// with the query's part across the centroid, were it a random direction (1/√dimensions).
    Optimistic(f32),
}

impl Route {
    /// A list's key, least first: of its `span`, its longest vector, and `upper`, the most a product
    /// in it can be. `length`: the query's.
    #[inline]
    pub fn key(self, a: &Approach, span: Span, longest: f32, upper: f32, length: f32, padded: usize) -> f32 {
        match self {
            // 1 − ‖q/‖q‖ − c‖² / 2, from the product there is already.
            Route::Promise => -longest * ((1.0 - a.centroid_sq) / 2.0 + if length > 0.0 { a.product / length } else { 0.5 }),
            Route::Upper => -upper,
            Route::Optimistic(deviations) => -(span.along(a.product) + deviations / (padded as f32).sqrt() * a.across * span.radius),
        }
    }
}

/// The query's part across a list's centroid, and room for the list's axes.
pub struct Across {
    part: Vec<f32>,
    axes: Vec<f32>,
}

/// What a list's rests are at most in products with the query's part across its centroid: `along` the
/// axes, and `left` times the length of a remainder.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Most {
    pub along: f32,
    pub left: f32,
    pub radius: f32,
}

impl Most {
    /// Of the rests no longer than `radius` (the whole list's, or a block's: what the axes leave of a
    /// rest is no longer than the rest).
    #[inline]
    pub fn of(&self, radius: f32) -> f32 {
        self.along + self.left * self.radius.min(radius)
    }
}

impl Across {
    pub fn new(padded: usize) -> Across {
        Across { part: vec![0.0; padded], axes: vec![0.0; MAX_AXES * padded] }
    }

    /// For another list: what is left of `q` without `along`, its part along the centroid.
    pub fn set(&mut self, q: &[f32], along: &[f32]) {
        self.part.iter_mut().zip(q).zip(along).for_each(|((x, &q), &a)| *x = q - a);
    }

    /// Against list `c`'s axes. None if it has none, or if by those alone, whatever they leave, it isn't
    /// `ruled_out` (which is given the most along them): the rest is then not worth working out.
    pub fn most(&mut self, summaries: &SummariesRef<'_>, c: usize, ruled_out: impl FnOnce(f32) -> bool) -> Option<Most> {
        let p = self.part.len();
        let axes = *summaries.starts.get(c)? as usize..*summaries.starts.get(c + 1)? as usize;
        if axes.is_empty() {
            return None;
        }
        let directions = summaries.directions[axes.start * p..axes.end * p].chunks_exact(p);
        let mut along = 0f32;
        let mut products = [0f32; MAX_AXES];
        for (((axis, direction), kept), product) in summaries.axes[axes].iter().zip(directions).zip(self.axes.chunks_exact_mut(p)).zip(&mut products) {
            decode(direction, axis.scale, kept);
            *product = dot(&self.part, kept);
            along += (axis.max * *product).max(axis.min * *product);
        }
        if !ruled_out(along) {
            return None;
        }
        // (A list of fewer axes: the others' products are 0, whatever was left there.)
        Some(Most { along, left: left(&self.part, &self.axes, &products), radius: summaries.radius[c] })
    }
}

/// ‖part − Σⱼ productsⱼ axesⱼ‖. (Measured, not worked out from lengths, which would cancel.)
fn left(part: &[f32], axes: &[f32], products: &[f32; MAX_AXES]) -> f32 {
    const LANES: usize = 16;
    let (a, rest) = axes.split_at(part.len());
    let (b, rest) = rest.split_at(part.len());
    let (c, d) = rest.split_at(part.len());
    let mut sums = [0f32; LANES];
    for ((((part, a), b), c), d) in part.chunks_exact(LANES).zip(a.chunks_exact(LANES)).zip(b.chunks_exact(LANES)).zip(c.chunks_exact(LANES)).zip(d.chunks_exact(LANES)) {
        for i in 0..LANES {
            let left = part[i] - (products[0] * a[i] + products[1] * b[i]) - (products[2] * c[i] + products[3] * d[i]);
            sums[i] += left * left;
        }
    }
    sums.iter().sum::<f32>().sqrt()
}

// MARK: Clustering

/// What a direction's centroid is the middle of.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Weighting {
    /// Every direction counts the same, whatever the vector's length.
    #[default]
    Even,
    /// A direction counts for its vector's squared length: what it leaves across its centroid,
    /// ‖x‖² sin²θ, is what its code has to tell apart.
    Mean,
    /// The same, and towards the axis that leaves the least (a step of power iteration a round,
    /// where `Mean` takes the mean).
    Axis,
}

/// How a generation's lists of directions are made (dot product's).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clustering {
    pub weighting: Weighting,
    /// Of Lloyd's algorithm.
    pub iterations: usize,
}

impl Default for Clustering {
    fn default() -> Clustering {
        Clustering { weighting: Weighting::Even, iterations: 8 }
    }
}

impl Clustering {
    /// What each of these rows counts for, as a share of the longest's (none: all the same).
    pub(crate) fn weights(&self, rows: &[f32], dims: usize) -> Vec<f32> {
        if self.weighting == Weighting::Even {
            return Vec::new();
        }
        let squares: Vec<f32> = rows.par_chunks(dims).map(|r| dot(r, r)).collect();
        let most = squares.iter().copied().fold(0f32, f32::max);
        if most > 0.0 && most.is_finite() { squares.into_iter().map(|s| s / most).collect() } else { Vec::new() }
    }

    /// Moves every centroid to the middle of the rows assigned to it (one of none stays).
    pub(crate) fn update(&self, rows: &[f32], assign: &[usize], weight: &dyn Fn(usize) -> f64, dims: usize, centroids: &mut [f32]) {
        let mut sums = vec![0f64; centroids.len()];
        let mut counts = vec![0f64; centroids.len() / dims];
        for (i, (row, &a)) in rows.chunks_exact(dims).zip(assign).enumerate() {
            let centroid = a * dims..(a + 1) * dims;
            let by = match self.weighting {
                Weighting::Even | Weighting::Mean => weight(i),
                Weighting::Axis => weight(i) * dot(row, &centroids[centroid.clone()]).max(0.0) as f64,
            };
            counts[a] += by;
            sums[centroid].iter_mut().zip(row).for_each(|(s, &v)| *s += by * v as f64);
        }
        for ((centroid, sum), &count) in centroids.chunks_exact_mut(dims).zip(sums.chunks_exact(dims)).zip(&counts) {
            if count > 0.0 {
                centroid.iter_mut().zip(sum).for_each(|(c, &s)| *c = (s / count) as f32);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One list of 64 dimensions, its centroid along the last, of these rests across it.
    fn one(rests: &[Vec<f32>]) -> Summaries {
        let mut centroid = vec![0f32; 64];
        centroid[63] = 0.5;
        let along = vec![2.0; rests.len()];
        let lists = Lists {
            centroids: &centroid,
            padded: 64,
            offsets: &[0, rests.len() as u32],
            along: &along,
            rest: &|j| dot(&rests[j], &rests[j]).sqrt(),
            rotated: &|j| rests[j].iter().zip(&centroid).map(|(r, c)| r + 2.0 * c).collect(),
        };
        Summaries::build(&lists, MAX_AXES)
    }

    /// Axes are kept where they say something, as few as say it, and nowhere else: not of rests of no
    /// length, of one that isn't a number, of too few, or of rests that point everywhere.
    #[test]
    fn lists_keep_the_axes_they_gain_by() {
        let rest = |of: &[(usize, f32)]| -> Vec<f32> {
            let mut r = vec![0f32; 64];
            of.iter().for_each(|&(d, x)| r[d] = x);
            r
        };
        let none = |rests: Vec<Vec<f32>>| one(&rests).axes.is_empty();
        assert!(none(vec![rest(&[]); 100]));
        assert!(none(vec![rest(&[(3, f32::NAN)]); 100]));
        assert!(none(vec![rest(&[(3, f32::MAX)]); 100]));
        assert!(none((0..31).map(|i| rest(&[(3, i as f32)])).collect()));
        assert!(none((0..126).map(|i| rest(&[(i % 63, if i < 63 { 1.0 } else { -1.0 })])).collect()), "as long in every direction");
        // One direction; two; and one in every vector the same.
        let line = one(&(0..100).map(|i| rest(&[(3, i as f32 - 30.0)])).collect::<Vec<_>>());
        assert_eq!((line.axes.len(), line.directions.len(), &line.starts[..]), (1, 64, &[0, 1][..]));
        assert!(line.radius[0] < 1e-3 && line.centroid_sq == [0.25]);
        let (least, greatest) = (line.axes[0].min.min(-line.axes[0].max), line.axes[0].max.max(-line.axes[0].min));
        assert!((greatest - 69.0).abs() < 0.5 && (least + 69.0).abs() < 0.5, "{:?}", line.axes);
        let plane = one(&(0..100).map(|i| rest(&[(3, i as f32 - 30.0), (40, (i * 37 % 100) as f32 - 50.0)])).collect::<Vec<_>>());
        assert!(plane.axes.len() == 2 && plane.radius[0] < 1e-1, "{:?} {:?}", plane.axes, plane.radius);
        assert_eq!(one(&vec![rest(&[(9, 1e-20)]); 100]).axes.len(), 1, "however short");
        // At most four bytes a vector.
        assert!(plane.axes.len() * (64 + size_of::<Axis>()) <= BYTES_A_VECTOR * 100);
    }
}
