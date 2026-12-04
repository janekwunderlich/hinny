//! The vector scan's widest kernels, chosen when the program runs: on x86-64 with AVX2 the bounds
//! of a block's codes are worked out eight at a time, and with AVX-512 (F and BW) sixteen at a
//! time, as are the block's sums. `vector` has the baseline each falls back to (SSE2 there, NEON
//! on ARM), and does the codes these leave over. On ARM, a query's lookup tables.
//!
//! Every bound is the arithmetic of `QueryCode`'s one-at-a-time functions, in their order and
//! without fused multiply-adds, so it is the same number to the bit and the same codes pass
//! whichever processor a search runs on (`tests` compares all of them).

/// Whether the processor has what the AVX2 kernels need (asked once).
#[cfg(target_arch = "x86_64")]
#[inline]
pub(crate) fn avx2() -> bool {
    static HAS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *HAS.get_or_init(|| is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") && is_x86_feature_detected!("f16c"))
}

/// Whether the processor has what the AVX-512 kernels need (asked once).
#[cfg(target_arch = "x86_64")]
#[inline]
pub(crate) fn avx512() -> bool {
    static HAS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *HAS.get_or_init(|| avx2() && is_x86_feature_detected!("avx512f") && is_x86_feature_detected!("avx512bw"))
}

/// What is the same for every code's bound on a distance (`QueryCode::estimate_weighted`).
#[cfg(target_arch = "x86_64")]
#[derive(Clone, Copy)]
pub(crate) struct Distance {
    pub delta: f32,
    pub low: f32,
    pub sum: f32,
    pub sqrt_p: f32,
    pub bound_scale: f32,
    pub norm: f32,
    /// What a code's lower bound must be under.
    pub threshold: f32,
}

/// And for its bound on a product (`QueryCode::product_weighted`).
#[cfg(target_arch = "x86_64")]
#[derive(Clone, Copy)]
pub(crate) struct Product {
    pub per_weight: f32,
    pub per_one: f32,
    pub shift: f32,
    pub bound_scale: f32,
    pub norm: f32,
    /// ⟨q, c⟩, and what a code's bound must be over.
    pub product: f32,
    pub least: f32,
}

/// `QueryCode::build_lut` with NEON: the 16 entries of a group's table are each one of (0, u₀, u₁,
/// u₀ + u₁) and one of (0, u₂, u₃, u₂ + u₃) added up, and both are lookups, in sixteen values and
/// their sums two by two. A table is then two lookups and an addition, where four masked copies of
/// its values were four loads, four ands and three additions: 240 → 68 ns for 1,536 dimensions on
/// an M5 Pro, 31 → 5 for 256.
#[cfg(target_arch = "aarch64")]
pub(crate) fn build_lut(u: &[u8], lut: &mut [u8]) {
    use std::arch::aarch64::*;
    /// For group g of four and each half of its values, where entry p's share is: value i of the
    /// sixteen at i, the sum of values 2i and 2i + 1 at 16 + i, and zero for an index past both.
    const PLACES: [[[u8; 16]; 2]; 4] = {
        let mut places = [[[0xffu8; 16]; 2]; 4];
        let mut g = 0;
        while g < 4 {
            let mut p = 0;
            while p < 16 {
                let mut half = 0;
                while half < 2 {
                    let first = 4 * g + 2 * half;
                    places[g][half][p] = match p >> (2 * half) & 3 {
                        0 => 0xff,
                        1 => first as u8,
                        2 => first as u8 + 1,
                        _ => (16 + first / 2) as u8,
                    };
                    half += 1;
                }
                p += 1;
            }
            g += 1;
        }
        places
    };
    assert!(u.len().is_multiple_of(16) && lut.len() >= 4 * u.len());
    // SAFETY: NEON is part of aarch64; every sixteen of `u` are read and the 64 entries of their
    // four tables written, within both.
    unsafe {
        let places = PLACES.map(|group| group.map(|half| vld1q_u8(half.as_ptr())));
        for i in (0..u.len()).step_by(16) {
            let values = vld1q_u8(u.as_ptr().add(i));
            let both = uint8x16x2_t(values, vpaddq_u8(values, values));
            for (g, [low, high]) in places.iter().enumerate() {
                vst1q_u8(lut.as_mut_ptr().add(4 * i + 16 * g), vaddq_u8(vqtbl2q_u8(both, *low), vqtbl2q_u8(both, *high)));
            }
        }
    }
}

#[cfg(target_arch = "x86_64")]
pub(crate) use x86::{below, below_along};

#[cfg(target_arch = "x86_64")]
pub(crate) mod x86 {
    use std::arch::x86_64::*;

    use super::{Distance, Product, avx2, avx512};
    use crate::vector::{Pre, WIDEN};

    /// Of a block's first codes, as many as these kernels take (the second number, a multiple of
    /// eight; 0 without AVX2), a bit for each that is `among` those asked about and whose lower
    /// bound is under the threshold.
    #[inline]
    pub(crate) fn below(of: &Distance, weighted: &[u32; 32], pre: &[Pre], among: u32) -> (u32, usize) {
        let n = pre.len().min(32);
        // SAFETY (of both): the processor has what each needs, and they read the first `n` (at
        // most 32) sums and `Pre`s, in whole registers.
        if n >= 16 && avx512() {
            return unsafe { below_avx512(of, weighted, &pre[..n], among) };
        }
        if n >= 8 && avx2() { unsafe { below_avx2(of, weighted, &pre[..n], among) } } else { (0, 0) }
    }

    /// `below` for dot product: those whose product can be over the least.
    #[inline]
    pub(crate) fn below_along(of: &Product, weighted: &[u32; 32], pre: &[Pre], along: &[f32], among: u32) -> (u32, usize) {
        let n = pre.len().min(along.len()).min(32);
        // SAFETY (of both): as in `below`, and they read the first `n` lengths.
        if n >= 16 && avx512() {
            return unsafe { below_along_avx512(of, weighted, &pre[..n], &along[..n], among) };
        }
        if n >= 8 && avx2() { unsafe { below_along_avx2(of, weighted, &pre[..n], &along[..n], among) } } else { (0, 0) }
    }

    /// The fields of eight `Pre`s, each in a register of its own: (inv_ip, err, norm, ones).
    ///
    /// # Safety
    /// `pre` points to eight `Pre`s.
    #[inline]
    #[target_feature(enable = "avx2")]
    unsafe fn fields8(pre: *const Pre) -> (__m256, __m256, __m256, __m256) {
        // SAFETY: each load is one of the eight `Pre`s (four floats, `repr(C)`).
        unsafe {
            // `Pre`s i and i + 4 in the halves of a register, so that the transpose of four,
            // which works within halves, leaves the eight in their order.
            let row = |i: usize| _mm256_insertf128_ps::<1>(_mm256_castps128_ps256(_mm_loadu_ps(pre.add(i) as *const f32)), _mm_loadu_ps(pre.add(i + 4) as *const f32));
            let (r0, r1, r2, r3) = (row(0), row(1), row(2), row(3));
            let (t0, t1, t2, t3) = (_mm256_unpacklo_ps(r0, r1), _mm256_unpacklo_ps(r2, r3), _mm256_unpackhi_ps(r0, r1), _mm256_unpackhi_ps(r2, r3));
            (_mm256_shuffle_ps::<0x44>(t0, t1), _mm256_shuffle_ps::<0xEE>(t0, t1), _mm256_shuffle_ps::<0x44>(t2, t3), _mm256_shuffle_ps::<0xEE>(t2, t3))
        }
    }

    /// `below`, eight at a time.
    ///
    /// # Safety
    /// The processor has AVX2; `pre` holds at most 32.
    #[target_feature(enable = "avx2")]
    pub(super) unsafe fn below_avx2(of: &Distance, weighted: &[u32; 32], pre: &[Pre], among: u32) -> (u32, usize) {
        let done = pre.len() / 8 * 8;
        let mut passed = 0u32;
        for i in (0..done).step_by(8) {
            if among >> i & 0xFF == 0 {
                continue;
            }
            // SAFETY: eight sums and eight `Pre`s from `i`, under `done`.
            unsafe {
                let (inv_ip, err, norm, ones) = fields8(pre.as_ptr().add(i));
                let w = _mm256_cvtepi32_ps(_mm256_loadu_si256(weighted.as_ptr().add(i) as *const __m256i));
                let s = _mm256_add_ps(_mm256_mul_ps(w, _mm256_set1_ps(of.delta)), _mm256_mul_ps(ones, _mm256_set1_ps(of.low)));
                let oq = _mm256_div_ps(_mm256_sub_ps(_mm256_mul_ps(s, _mm256_set1_ps(2.0)), _mm256_set1_ps(of.sum)), _mm256_set1_ps(of.sqrt_p));
                let est = _mm256_mul_ps(oq, inv_ip);
                let bound = _mm256_mul_ps(err, _mm256_set1_ps(of.bound_scale));
                let base = _mm256_add_ps(_mm256_mul_ps(norm, norm), _mm256_set1_ps(of.norm * of.norm));
                let two = _mm256_mul_ps(_mm256_mul_ps(norm, _mm256_set1_ps(2.0)), _mm256_set1_ps(of.norm));
                let low = _mm256_max_ps(_mm256_sub_ps(base, _mm256_mul_ps(two, _mm256_add_ps(est, bound))), _mm256_setzero_ps());
                passed |= (_mm256_movemask_ps(_mm256_cmp_ps::<_CMP_LT_OQ>(low, _mm256_set1_ps(of.threshold))) as u32) << i;
            }
        }
        (passed & among, done)
    }

    /// `below_along`, eight at a time.
    ///
    /// # Safety
    /// The processor has AVX2; `pre` holds at most 32, and `along` as many.
    #[target_feature(enable = "avx2")]
    pub(super) unsafe fn below_along_avx2(of: &Product, weighted: &[u32; 32], pre: &[Pre], along: &[f32], among: u32) -> (u32, usize) {
        let done = pre.len() / 8 * 8;
        let mut passed = 0u32;
        for i in (0..done).step_by(8) {
            if among >> i & 0xFF == 0 {
                continue;
            }
            // SAFETY: eight sums, eight `Pre`s and eight lengths from `i`, under `done`.
            unsafe {
                let (inv_ip, err, norm, ones) = fields8(pre.as_ptr().add(i));
                let w = _mm256_cvtepi32_ps(_mm256_loadu_si256(weighted.as_ptr().add(i) as *const __m256i));
                let oq = _mm256_sub_ps(_mm256_add_ps(_mm256_mul_ps(w, _mm256_set1_ps(of.per_weight)), _mm256_mul_ps(ones, _mm256_set1_ps(of.per_one))), _mm256_set1_ps(of.shift));
                let most = _mm256_min_ps(_mm256_add_ps(_mm256_mul_ps(oq, inv_ip), _mm256_mul_ps(err, _mm256_set1_ps(of.bound_scale))), _mm256_set1_ps(1.0));
                let most = _mm256_add_ps(_mm256_mul_ps(_mm256_loadu_ps(along.as_ptr().add(i)), _mm256_set1_ps(of.product)), _mm256_mul_ps(_mm256_mul_ps(norm, _mm256_set1_ps(of.norm)), most));
                passed |= (_mm256_movemask_ps(_mm256_cmp_ps::<_CMP_GT_OQ>(most, _mm256_set1_ps(of.least))) as u32) << i;
            }
        }
        (passed & among, done)
    }

    /// The fields of sixteen `Pre`s, each in a register of its own: (inv_ip, err, norm, ones).
    ///
    /// # Safety
    /// `pre` points to sixteen `Pre`s.
    #[inline]
    #[target_feature(enable = "avx512f")]
    unsafe fn fields16(pre: *const Pre) -> (__m512, __m512, __m512, __m512) {
        // SAFETY: each load is one of the sixteen `Pre`s (four floats, `repr(C)`).
        unsafe {
            // As `fields8`: `Pre`s i, i + 4, i + 8 and i + 12 in the quarters of a register.
            let one = |i: usize| _mm_loadu_ps(pre.add(i) as *const f32);
            let row = |i: usize| {
                let v = _mm512_insertf32x4::<1>(_mm512_castps128_ps512(one(i)), one(i + 4));
                _mm512_insertf32x4::<3>(_mm512_insertf32x4::<2>(v, one(i + 8)), one(i + 12))
            };
            let (r0, r1, r2, r3) = (row(0), row(1), row(2), row(3));
            let (t0, t1, t2, t3) = (_mm512_unpacklo_ps(r0, r1), _mm512_unpacklo_ps(r2, r3), _mm512_unpackhi_ps(r0, r1), _mm512_unpackhi_ps(r2, r3));
            (_mm512_shuffle_ps::<0x44>(t0, t1), _mm512_shuffle_ps::<0xEE>(t0, t1), _mm512_shuffle_ps::<0x44>(t2, t3), _mm512_shuffle_ps::<0xEE>(t2, t3))
        }
    }

    /// `below`, sixteen at a time, and eight of what is left.
    ///
    /// # Safety
    /// The processor has AVX-512 F and AVX2; `pre` holds at most 32.
    #[target_feature(enable = "avx512f,avx2")]
    pub(super) unsafe fn below_avx512(of: &Distance, weighted: &[u32; 32], pre: &[Pre], among: u32) -> (u32, usize) {
        let mut passed = 0u32;
        let mut i = 0;
        while i + 16 <= pre.len() {
            if among >> i & 0xFFFF != 0 {
                // SAFETY: sixteen sums and sixteen `Pre`s from `i`, within both.
                unsafe {
                    let (inv_ip, err, norm, ones) = fields16(pre.as_ptr().add(i));
                    let w = _mm512_cvtepi32_ps(_mm512_loadu_si512(weighted.as_ptr().add(i) as *const __m512i));
                    let s = _mm512_add_ps(_mm512_mul_ps(w, _mm512_set1_ps(of.delta)), _mm512_mul_ps(ones, _mm512_set1_ps(of.low)));
                    let oq = _mm512_div_ps(_mm512_sub_ps(_mm512_mul_ps(s, _mm512_set1_ps(2.0)), _mm512_set1_ps(of.sum)), _mm512_set1_ps(of.sqrt_p));
                    let est = _mm512_mul_ps(oq, inv_ip);
                    let bound = _mm512_mul_ps(err, _mm512_set1_ps(of.bound_scale));
                    let base = _mm512_add_ps(_mm512_mul_ps(norm, norm), _mm512_set1_ps(of.norm * of.norm));
                    let two = _mm512_mul_ps(_mm512_mul_ps(norm, _mm512_set1_ps(2.0)), _mm512_set1_ps(of.norm));
                    let low = _mm512_max_ps(_mm512_sub_ps(base, _mm512_mul_ps(two, _mm512_add_ps(est, bound))), _mm512_setzero_ps());
                    passed |= (_mm512_cmp_ps_mask::<_CMP_LT_OQ>(low, _mm512_set1_ps(of.threshold)) as u32) << i;
                }
            }
            i += 16;
        }
        rest(passed & among, i, pre.len(), |from| {
            let mut sums = [0u32; 32];
            sums[..32 - from].copy_from_slice(&weighted[from..]);
            // SAFETY: the processor has AVX2; under 16 codes are left.
            unsafe { below_avx2(of, &sums, &pre[from..], among >> from) }
        })
    }

    /// `below_along`, sixteen at a time, and eight of what is left.
    ///
    /// # Safety
    /// The processor has AVX-512 F and AVX2; `pre` holds at most 32, and `along` as many.
    #[target_feature(enable = "avx512f,avx2")]
    pub(super) unsafe fn below_along_avx512(of: &Product, weighted: &[u32; 32], pre: &[Pre], along: &[f32], among: u32) -> (u32, usize) {
        let mut passed = 0u32;
        let mut i = 0;
        while i + 16 <= pre.len() {
            if among >> i & 0xFFFF != 0 {
                // SAFETY: sixteen sums, sixteen `Pre`s and sixteen lengths from `i`, within all.
                unsafe {
                    let (inv_ip, err, norm, ones) = fields16(pre.as_ptr().add(i));
                    let w = _mm512_cvtepi32_ps(_mm512_loadu_si512(weighted.as_ptr().add(i) as *const __m512i));
                    let oq = _mm512_sub_ps(_mm512_add_ps(_mm512_mul_ps(w, _mm512_set1_ps(of.per_weight)), _mm512_mul_ps(ones, _mm512_set1_ps(of.per_one))), _mm512_set1_ps(of.shift));
                    let most = _mm512_min_ps(_mm512_add_ps(_mm512_mul_ps(oq, inv_ip), _mm512_mul_ps(err, _mm512_set1_ps(of.bound_scale))), _mm512_set1_ps(1.0));
                    let most = _mm512_add_ps(_mm512_mul_ps(_mm512_loadu_ps(along.as_ptr().add(i)), _mm512_set1_ps(of.product)), _mm512_mul_ps(_mm512_mul_ps(norm, _mm512_set1_ps(of.norm)), most));
                    passed |= (_mm512_cmp_ps_mask::<_CMP_GT_OQ>(most, _mm512_set1_ps(of.least)) as u32) << i;
                }
            }
            i += 16;
        }
        rest(passed & among, i, pre.len(), |from| {
            let mut sums = [0u32; 32];
            sums[..32 - from].copy_from_slice(&weighted[from..]);
            // SAFETY: the processor has AVX2; under 16 codes are left.
            unsafe { below_along_avx2(of, &sums, &pre[from..], &along[from..], among >> from) }
        })
    }

    /// `passed` of the first `from` codes, and what `eight` says of those after, if there are eight.
    #[inline(always)]
    fn rest(passed: u32, from: usize, n: usize, eight: impl FnOnce(usize) -> (u32, usize)) -> (u32, usize) {
        if n - from < 8 {
            return (passed, from);
        }
        let (more, done) = eight(from);
        (passed | more << from, from + done)
    }

    /// `QueryCode::weighted_block`: a register holds four groups' tables, each in a quarter of its
    /// own, and one more their sixteen bytes of codes, so a shuffle is four groups for 16 codes.
    /// `lut` and `block` hold 16 bytes a group; the groups are a multiple of 16 (64 dimensions).
    ///
    /// # Safety
    /// The processor has AVX-512 F and BW; both slices hold `lut.len() / 16` groups, a multiple of
    /// sixteen.
    #[target_feature(enable = "avx512f,avx512bw")]
    pub(crate) unsafe fn weighted_block_avx512(lut: &[u8], block: &[u8], out: &mut [u32; 32]) {
        let groups = lut.len() / 16;
        debug_assert!(groups.is_multiple_of(16) && block.len() >= groups * 16);
        // SAFETY: loads are of 64 bytes at multiples of 64 below `groups` × 16 in `lut` and
        // `block`; the stores are the 32 sums.
        unsafe {
            let low4 = _mm512_set1_epi8(0x0f);
            let even = _mm512_set1_epi16(0x00ff);
            let mut wide = [_mm512_setzero_si512(); 2];
            let mut chunk = 0;
            while chunk < groups {
                let end = groups.min(chunk + WIDEN);
                // Sums in 16 bits, a quarter of the groups in each quarter: codes 0–15's even ones
                // and odd ones, then codes 16–31's. All the quarters' together still fit.
                let mut acc = [_mm512_setzero_si512(); 4];
                for g in (chunk..end).step_by(16) {
                    // Sixteen groups add up in bytes, four to a quarter (at most 4 · 60).
                    let (mut lo, mut hi) = (_mm512_setzero_si512(), _mm512_setzero_si512());
                    for r in 0..4 {
                        let b = _mm512_loadu_si512(block.as_ptr().add((g + 4 * r) * 16) as *const __m512i);
                        let t = _mm512_loadu_si512(lut.as_ptr().add((g + 4 * r) * 16) as *const __m512i);
                        lo = _mm512_add_epi8(lo, _mm512_shuffle_epi8(t, _mm512_and_si512(b, low4)));
                        hi = _mm512_add_epi8(hi, _mm512_shuffle_epi8(t, _mm512_and_si512(_mm512_srli_epi16::<4>(b), low4)));
                    }
                    acc[0] = _mm512_add_epi16(acc[0], _mm512_and_si512(lo, even));
                    acc[1] = _mm512_add_epi16(acc[1], _mm512_srli_epi16::<8>(lo));
                    acc[2] = _mm512_add_epi16(acc[2], _mm512_and_si512(hi, even));
                    acc[3] = _mm512_add_epi16(acc[3], _mm512_srli_epi16::<8>(hi));
                }
                // The four quarters of each added up, its eight sums then in one.
                let quarter = |v: __m512i| {
                    let half = _mm256_add_epi16(_mm512_castsi512_si256(v), _mm512_extracti64x4_epi64::<1>(v));
                    _mm_add_epi16(_mm256_castsi256_si128(half), _mm256_extracti128_si256::<1>(half))
                };
                for (w, pair) in wide.iter_mut().zip(acc.chunks_exact(2)) {
                    let (e, o) = (quarter(pair[0]), quarter(pair[1]));
                    let sums = _mm256_set_m128i(_mm_unpackhi_epi16(e, o), _mm_unpacklo_epi16(e, o));
                    *w = _mm512_add_epi32(*w, _mm512_cvtepu16_epi32(sums));
                }
                chunk = end;
            }
            _mm512_storeu_si512(out.as_mut_ptr() as *mut __m512i, wide[0]);
            _mm512_storeu_si512(out.as_mut_ptr().add(16) as *mut __m512i, wide[1]);
        }
    }
}

#[cfg(all(test, target_arch = "x86_64"))]
mod tests {
    use super::*;
    use crate::vector::{Pre, QueryCode};

    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
        fn unit(&mut self) -> f32 {
            (self.next() % 20_001) as f32 / 10_000.0 - 1.0
        }
    }

    /// (Miri runs the block sums where no processor at hand has AVX-512, a thousand times slower. It
    /// has no `vmaxps`, `vminps` or `vcmpps` for the bounds.)
    const ROUNDS: usize = if cfg!(miri) { 4 } else { 2000 };

    /// Every kernel the processor has picks, of the codes it takes, exactly those the arithmetic
    /// of one at a time picks, at any number of codes, threshold and filter.
    #[test]
    fn every_width_picks_the_codes_one_at_a_time_does() {
        eprintln!("AVX2: {}, AVX-512: {}", avx2(), avx512());
        let mut rng = Rng(99);
        let p = 256;
        let q: Vec<f32> = (0..p).map(|_| rng.unit()).collect();
        let c: Vec<f32> = (0..p).map(|_| 0.3 * rng.unit()).collect();
        let qc = QueryCode::new(&q, &c);
        for round in 0..ROUNDS {
            let n = if round % 4 == 0 { 32 } else { (rng.next() % 33) as usize };
            let weighted: [u32; 32] = std::array::from_fn(|_| (rng.next() % (15 * p as u64)) as u32);
            let pre: Vec<Pre> = (0..n)
                .map(|_| {
                    let ip = 0.5 + (rng.next() % 500) as f32 / 1000.0;
                    Pre { inv_ip: 1.0 / ip, err: (1.0 - ip * ip).sqrt() / ip, norm: (rng.next() % 2000) as f32 / 1000.0, ones: (rng.next() % p as u64) as f32 }
                })
                .collect();
            let along: Vec<f32> = (0..n).map(|_| 3.0 * rng.unit()).collect();
            let product = 5.0 * rng.unit();
            let lows: Vec<f32> = (0..n).map(|i| qc.estimate_weighted(weighted[i], &pre[i]).1).collect();
            let mosts: Vec<f32> = (0..n).map(|i| qc.product_weighted(weighted[i], &pre[i], along[i], product).1).collect();
            let among = if round % 3 == 0 { rng.next() as u32 } else { u32::MAX };
            let bits = |done: usize, pass: &dyn Fn(usize) -> bool| (0..done).filter(|&i| pass(i) && among >> i & 1 == 1).fold(0u32, |m, i| m | 1 << i);
            // Thresholds: none pass, all, some, and the bounds themselves (the comparison is strict).
            for t in [0.0, 1.0, 2.5, f32::INFINITY].into_iter().chain(lows.iter().copied()) {
                let of = qc.distance_terms(t);
                let check = |(passed, done): (u32, usize), width: usize| {
                    assert_eq!(done, n / width * width, "{n} codes");
                    assert_eq!(passed, bits(done, &|i| lows[i] < t), "round {round}, {n} codes, under {t}");
                };
                // SAFETY (here and below): each only where the processor has what it needs; `n`
                // is 32 at most, and `along` as long as `pre`.
                if avx2() {
                    check(unsafe { x86::below_avx2(&of, &weighted, &pre, among) }, 8);
                }
                if avx512() {
                    check(unsafe { x86::below_avx512(&of, &weighted, &pre, among) }, 8);
                }
            }
            for least in [f32::NEG_INFINITY, -2.5, 0.0, 4.0].into_iter().chain(mosts.iter().copied()) {
                let of = qc.product_terms(product, least);
                let check = |(passed, done): (u32, usize), width: usize| {
                    assert_eq!(done, n / width * width, "{n} codes");
                    assert_eq!(passed, bits(done, &|i| mosts[i] > least), "round {round}, {n} codes, over {least}");
                };
                if avx2() {
                    check(unsafe { x86::below_along_avx2(&of, &weighted, &pre, &along, among) }, 8);
                }
                if avx512() {
                    check(unsafe { x86::below_along_avx512(&of, &weighted, &pre, &along, among) }, 8);
                }
            }
        }
    }

    /// The AVX-512 block sums against plain lookups, at widths that aren't powers of two and past
    /// where 16 bits would wrap, with the largest tables there can be among them.
    #[test]
    fn avx512_block_sums_are_the_plain_ones() {
        if !avx512() {
            eprintln!("no AVX-512 F and BW here");
            return;
        }
        let mut rng = Rng(7);
        for groups in [16usize, 64, 96, 192, 384, 1088, 1104, 2256] {
            for largest in [false, true] {
                let lut: Vec<u8> = (0..groups * 16).map(|_| if largest { 60 } else { (rng.next() % 61) as u8 }).collect();
                let block: Vec<u8> = (0..groups * 16).map(|_| rng.next() as u8).collect();
                let mut want = [0u32; 32];
                for (t, codes) in lut.chunks_exact(16).zip(block.chunks_exact(16)) {
                    for (k, &b) in codes.iter().enumerate() {
                        want[k] += t[(b & 15) as usize] as u32;
                        want[k + 16] += t[(b >> 4) as usize] as u32;
                    }
                }
                let mut got = [u32::MAX; 32];
                // SAFETY: checked above; both hold `groups` × 16 bytes, a multiple of 16 groups.
                unsafe { x86::weighted_block_avx512(&lut, &block, &mut got) };
                assert_eq!(got, want, "{groups} groups");
            }
        }
    }
}
