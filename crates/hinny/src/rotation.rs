//! The random orthogonal rotation vectors are coded in: O(D log D), and no wider than it must be.
//!
//! RaBitQ's codes keep a sign per dimension, and its error bound holds for a randomly rotated
//! vector. A randomized Hadamard transform rotates in O(D log D), but a Hadamard transform only
//! comes in powers of two, and padding to one made 384, 768 and 1,536 dimensions (most embedding
//! models') a third wider than they are: a third more code to store and to scan, for dimensions
//! that hold nothing.
//!
//! So a width is a multiple of 64 (whole words of code, whole groups of FastScan's), and one that
//! isn't a power of two is cut into windows that are (384 = 256 + 128). Each round gives every
//! dimension a random sign, takes a Hadamard transform of every window, the longest first in one
//! round and last in the next, so that the cuts fall elsewhere, and then mixes the vector's two
//! halves with a butterfly, (a + b, a − b) / √2, one step of Kac's walk. Every step is
//! orthogonal, so the whole is.
//!
//! The RaBitQ library's FHT–Kac rotator transforms one window a round instead, at the start of
//! the vector and at its end in turn. At 3 · 2ᵏ dimensions that leaves some coordinates and their
//! butterfly partners outside the window in alternate rounds: a vector along such an axis keeps
//! a sixteenth of its squared length in one place, where a 384th is its share
//! (`every_coordinate_spreads_over_all_of_them` follows it). With every dimension in a window in
//! every round, the most any place holds is within a tenth of its share.
//!
//! A power of two is rotated as it always was, to the bit, which is also what a segment of an
//! earlier version of any dimension is: the width it was written with says which
//! (`Rotation::of_width`).

use crate::vector::{VectorRef, f16_to_f32};

/// How wide `dims` dimensions are coded: the next multiple of 64.
pub fn width(dims: usize) -> usize {
    dims.next_multiple_of(64).max(64)
}

/// How wide they were before a width had to be no power of two.
pub fn power_width(dims: usize) -> usize {
    dims.next_power_of_two().max(64)
}

/// Whether vectors of `dims` dimensions can have been coded `padded` wide, by this build or an
/// earlier one.
pub fn fits(dims: usize, padded: usize) -> bool {
    dims != 0 && (dims.checked_next_multiple_of(64) == Some(padded) || dims.checked_next_power_of_two().map(|d| d.max(64)) == Some(padded))
}

#[derive(Clone, Debug)]
pub struct Rotation {
    pub dims: usize,
    pub padded: usize,
    pub seed: u64,
    rounds: Vec<Round>,
}

/// One round: signs, a Hadamard transform of every window, and (with more than one window) a
/// butterfly of the two halves.
#[derive(Clone, Debug)]
struct Round {
    /// Each dimension's random sign, times what makes the rest of the round keep lengths.
    signs: Vec<f32>,
    /// How long each window is, from the first dimension on.
    windows: Vec<usize>,
}

/// Rounds of the transform of a power of two, and of one of several windows.
const ROUNDS: usize = 3;
const WINDOWED_ROUNDS: usize = 4;

/// The powers of two `padded` is the sum of, the greatest first; every one 64 at least.
fn windows(padded: usize) -> Vec<usize> {
    (0..usize::BITS).rev().map(|b| 1 << b).filter(|w| padded & w != 0).collect()
}

impl Rotation {
    /// The rotation vectors of `dims` dimensions are coded with now.
    pub fn new(dims: usize, seed: u64) -> Rotation {
        Rotation::of_width(dims, width(dims), seed)
    }

    /// The one for codes `padded` wide, a multiple of 64 no less than `dims`: what a segment or a
    /// generation says it is of.
    pub fn of_width(dims: usize, padded: usize, seed: u64) -> Rotation {
        assert!(padded >= dims && padded.is_multiple_of(64) && padded > 0, "{dims} dimensions can't be {padded} wide");
        let mut s = seed | 1;
        let mut next = || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        };
        let windows = windows(padded);
        // The butterfly makes everything √2 times as long, the transform of a window √its length.
        let (rounds, butterfly) = if windows.len() == 1 { (ROUNDS, 1.0) } else { (WINDOWED_ROUNDS, std::f32::consts::FRAC_1_SQRT_2) };
        let mut rounds: Vec<Round> = (0..rounds)
            .map(|r| {
                let windows: Vec<usize> = if r % 2 == 0 { windows.clone() } else { windows.iter().rev().copied().collect() };
                Round { signs: windows.iter().flat_map(|&w| std::iter::repeat_n(butterfly / (w as f32).sqrt(), w)).collect(), windows }
            })
            .collect();
        // Drawn dimension by dimension, a sign for every round: the order segments were built with.
        for i in 0..padded {
            for round in &mut rounds {
                if next() & 1 != 0 {
                    round.signs[i] = -round.signs[i];
                }
            }
        }
        Rotation { dims, padded, seed, rounds }
    }

    /// The rotated vector (length `padded`).
    pub fn apply(&self, v: &[f32]) -> Vec<f32> {
        self.apply_ref(VectorRef::F32(v))
    }

    /// `apply`, decoding a half-precision vector straight into the transform's buffer.
    pub fn apply_ref(&self, v: VectorRef<'_>) -> Vec<f32> {
        #[cfg(target_arch = "x86_64")]
        if crate::simd::avx2() {
            // SAFETY: the processor has AVX2 and FMA.
            return unsafe { self.apply_ref_avx2(v) };
        }
        self.apply_ref_portable(v)
    }

    /// The portable loops, compiled again for AVX2 and FMA.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2,fma")]
    unsafe fn apply_ref_avx2(&self, v: VectorRef<'_>) -> Vec<f32> {
        self.apply_ref_portable(v)
    }

    #[inline(always)]
    pub(crate) fn apply_ref_portable(&self, v: VectorRef<'_>) -> Vec<f32> {
        let mut x = vec![0f32; self.padded];
        let n = v.len().min(self.dims);
        match v {
            VectorRef::F32(f) => x[..n].copy_from_slice(&f[..n]),
            VectorRef::F16(h) => x[..n].iter_mut().zip(h).for_each(|(x, &h)| *x = f16_to_f32(h)),
        }
        for round in &self.rounds {
            for (xi, s) in x.iter_mut().zip(&round.signs) {
                *xi *= s;
            }
            let mut rest = &mut x[..];
            for &w in &round.windows {
                let (window, after) = rest.split_at_mut(w);
                fwht(window);
                rest = after;
            }
            if round.windows.len() > 1 {
                butterfly(&mut x);
            }
        }
        x
    }
}

/// (a + b, a − b) of each place in the first half and its place in the second.
#[inline(always)]
fn butterfly(x: &mut [f32]) {
    let (lo, hi) = x.split_at_mut(x.len() / 2);
    for (a, b) in lo.iter_mut().zip(hi) {
        let (p, q) = (*a, *b);
        *a = p + q;
        *b = p - q;
    }
}

/// The fast Walsh–Hadamard transform, in place (`x.len()` a power of two, at least 4). The first
/// two stages on groups of four, the rest on halves of blocks as slices, which vectorize: with an
/// index per element they didn't, and rotating was a fifth of building a segment.
#[inline(always)]
fn fwht(x: &mut [f32]) {
    for c in x.chunks_exact_mut(4) {
        let (s0, s1, s2, s3) = (c[0] + c[1], c[0] - c[1], c[2] + c[3], c[2] - c[3]);
        c[0] = s0 + s2;
        c[1] = s1 + s3;
        c[2] = s0 - s2;
        c[3] = s1 - s3;
    }
    let mut h = 4;
    while h < x.len() {
        for block in x.chunks_exact_mut(2 * h) {
            butterfly(block);
        }
        h *= 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vector::{QueryCode, dist2, encode, normalize};

    const DIMS: [usize; 9] = [64, 128, 200, 256, 384, 512, 768, 1024, 1536];

    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
        fn normal(&mut self) -> f32 {
            (0..12).map(|_| (self.next() >> 40) as f32 / (1u64 << 24) as f32).sum::<f32>() - 6.0
        }
        fn unit(&mut self, dims: usize) -> Vec<f32> {
            let mut v: Vec<f32> = (0..dims).map(|_| self.normal()).collect();
            normalize(&mut v);
            v
        }
    }

    fn dot64(a: &[f32], b: &[f32]) -> f64 {
        a.iter().zip(b).map(|(x, y)| *x as f64 * *y as f64).sum()
    }

    #[test]
    fn widths() {
        for (dims, narrow, power) in [(1, 64, 64), (64, 64, 64), (65, 128, 128), (200, 256, 256), (300, 320, 512), (384, 384, 512), (768, 768, 1024), (1536, 1536, 2048), (3072, 3072, 4096)] {
            assert_eq!((width(dims), power_width(dims)), (narrow, power), "{dims}");
            assert!(fits(dims, narrow) && fits(dims, power));
            assert_eq!(Rotation::new(dims, 1).padded, narrow);
        }
        assert!(!fits(384, 448) && !fits(384, 256) && !fits(0, 64) && !fits(0, 0) && !fits(usize::MAX, 0) && !fits(384, 0));
    }

    /// Lengths and products are kept to 1e-6, at every width, for vectors of every direction and
    /// for those along an axis.
    #[test]
    fn lengths_and_products_are_kept() {
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
        let mut worst = 0f64;
        for dims in DIMS.into_iter().chain([300, 448, 704, 1472, 3072]) {
            for padded in [width(dims), power_width(dims)] {
                for seed in 1..=3 {
                    let r = Rotation::of_width(dims, padded, seed);
                    for turn in 0..20 {
                        let mut x = rng.unit(dims);
                        if turn % 4 == 0 {
                            x = vec![0.0; dims];
                            x[rng.next() as usize % dims] = 1.0;
                        }
                        let y = rng.unit(dims);
                        let (px, py) = (r.apply(&x), r.apply(&y));
                        assert_eq!(px.len(), padded);
                        let length = (dot64(&px, &px).sqrt() - dot64(&x, &x).sqrt()).abs();
                        let product = (dot64(&px, &py) - dot64(&x, &y)).abs();
                        worst = worst.max(length).max(product);
                        assert!(length < 1e-6 && product < 1e-6, "{dims} in {padded}: lengths off by {length:e}, products by {product:e}");
                    }
                }
            }
        }
        eprintln!("lengths and products kept to {worst:.1e}");
    }

    /// A vector along one axis ends up over all of them: every coordinate holds about its share of
    /// the length, from whichever axis, and rotated vectors look like normal ones (the mean of |x|
    /// is √(2/π) of their root mean square, which is what ⟨ō, o⟩ is, and the kurtosis 3).
    #[test]
    fn every_coordinate_spreads_over_all_of_them() {
        // Over the signs, a sign times a Hadamard transform spreads each window's squares evenly
        // and a butterfly averages the two halves': so the expected square at every place, from
        // an axis at any other, can be followed exactly.
        for padded in [192, 320, 384, 448, 704, 768, 1472, 1536, 1984, 3072] {
            let (mut least, mut most) = (f64::MAX, 0f64);
            for axis in (0..padded).step_by(32) {
                let mut e = vec![0f64; padded];
                e[axis] = 1.0;
                for round in &Rotation::of_width(padded, padded, 1).rounds {
                    let mut at = 0;
                    for &w in &round.windows {
                        let mean = e[at..at + w].iter().sum::<f64>() / w as f64;
                        e[at..at + w].fill(mean);
                        at += w;
                    }
                    for i in 0..padded / 2 {
                        let mean = (e[i] + e[i + padded / 2]) / 2.0;
                        (e[i], e[i + padded / 2]) = (mean, mean);
                    }
                }
                least = e.iter().fold(least, |a, &x| a.min(x * padded as f64));
                most = e.iter().fold(most, |a, &x| a.max(x * padded as f64));
            }
            eprintln!("{padded}: a coordinate holds {least:.3} to {most:.3} of its share");
            assert!(least > 0.9 && most < 1.1, "{padded}: {least} to {most}");
        }
        let mut rng = Rng(5);
        for dims in [384, 768] {
            for padded in [width(dims), power_width(dims)] {
                let (mut abs, mut fourth, mut n, mut largest) = (0f64, 0f64, 0f64, 0f64);
                for seed in 0..8 {
                    let r = Rotation::of_width(dims, padded, seed * 77 + 1);
                    for i in 0..48 {
                        // Along an axis, and along 1 to 5 of them.
                        let mut x = vec![0f32; dims];
                        for _ in 0..1 + i % 5 {
                            x[rng.next() as usize % dims] = rng.normal() + 0.1;
                        }
                        normalize(&mut x);
                        for y in r.apply(&x) {
                            let y = y as f64 * (padded as f64).sqrt();
                            abs += y.abs();
                            fourth += y.powi(4);
                            largest = largest.max(y.abs());
                            n += 1.0;
                        }
                    }
                }
                eprintln!("{dims} in {padded}: mean |x| {:.4}, kurtosis {:.3}, largest {largest:.2}", abs / n, fourth / n);
                assert!((abs / n - (2.0 / std::f64::consts::PI).sqrt()).abs() < 0.02, "{dims} in {padded}: mean |x| {}", abs / n);
                assert!((fourth / n - 3.0).abs() < 0.35, "{dims} in {padded}: kurtosis {}", fourth / n);
            }
        }
    }

    /// RaBitQ's lower bounds hold as often for vectors no wider than they are as for ones padded
    /// to a power of two, and are as far from the truth as their width makes them.
    #[test]
    fn bounds_hold_as_they_do_for_a_power_of_two() {
        for dims in [384usize, 768] {
            let measure = |padded: usize| {
                let mut rng = Rng(41);
                let (mut over, mut error, mut ip, mut n) = (0usize, 0f64, 0f64, 0usize);
                for seed in 0..4 {
                    let r = Rotation::of_width(dims, padded, 0x5EED_F0F0 ^ seed);
                    let zero = vec![0f32; padded];
                    for i in 0..1000 {
                        // Dense vectors, and vectors that lie along a few axes.
                        let sparse = |rng: &mut Rng| {
                            let mut v = vec![0f32; dims];
                            (0..6).for_each(|_| v[rng.next() as usize % 40] += rng.normal());
                            if normalize(&mut v) { v } else { rng.unit(dims) }
                        };
                        let (a, b) = if i % 2 == 0 { (rng.unit(dims), rng.unit(dims)) } else { (sparse(&mut rng), sparse(&mut rng)) };
                        let (ra, rb) = (r.apply(&a), r.apply(&b));
                        let mut code = vec![0u64; padded / 64];
                        let f = encode(&ra, &zero, &mut code);
                        let (est, low) = QueryCode::new(&rb, &zero).estimate(&code, f);
                        let truth = dist2(&a, &b);
                        over += (low > truth + 1e-4) as usize;
                        error += ((est - truth) as f64).powi(2);
                        ip += f.ip as f64;
                        n += 1;
                    }
                }
                (over as f64 / n as f64, (error / n as f64).sqrt(), ip / n as f64)
            };
            let (narrow, power) = (measure(width(dims)), measure(power_width(dims)));
            eprintln!("{dims}: bounds over the truth {:.3}% (power of two {:.3}%), RMS error {:.4} ({:.4}), ⟨ō, o⟩ {:.4} ({:.4})", 100.0 * narrow.0, 100.0 * power.0, narrow.1, power.1, narrow.2, power.2);
            assert!(narrow.0 <= power.0 + 0.002 && narrow.0 < 0.004, "{dims}: {} against {} of bounds over the truth", narrow.0, power.0);
            // A code's error goes as 1 / √width: no more than that for being a third narrower.
            let narrower = (power_width(dims) as f64 / width(dims) as f64).sqrt();
            assert!(narrow.1 < 1.1 * narrower * power.1, "{dims}: error {} against {}", narrow.1, power.1);
            assert!((narrow.2 - power.2).abs() < 0.005, "{dims}: ⟨ō, o⟩ {} against {}", narrow.2, power.2);
        }
    }
}
