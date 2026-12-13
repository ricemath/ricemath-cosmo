//! NEON lane kernels (2 f64 lanes, 4 f32 lanes). Same operations in the same order as
//! `batch::kernel`; no fused multiply-add. NEON is part of the aarch64 baseline.

fn rest<T>(s: &[T], i: usize) -> &[T] {
    s.get(i..).unwrap_or(&[])
}

fn rest_mut<T>(s: &mut [T], i: usize) -> &mut [T] {
    s.get_mut(i..).unwrap_or(&mut [])
}

macro_rules! kernels {
    ($m:ident, $t:ty, $v:ty, $l:literal, $load:ident, $store:ident, $set:ident, $mul:ident,
     $add:ident, $div:ident, $sqrt:ident) => {
        pub(in crate::simd) mod $m {
            use super::{rest, rest_mut};
            use crate::batch::kernel;
            use core::arch::aarch64::{$add, $div, $load, $mul, $set, $sqrt, $store};

            #[inline]
            #[target_feature(enable = "neon")]
            fn ld(c: &[$t]) -> $v {
                let Some(c) = c.first_chunk::<$l>() else {
                    return $set(0.0);
                };
                // SAFETY: `c` is a reference to exactly the lanes of one vector.
                unsafe { $load(c.as_ptr()) }
            }

            #[inline]
            #[target_feature(enable = "neon")]
            fn st(c: &mut [$t], v: $v) {
                let Some(c) = c.first_chunk_mut::<$l>() else {
                    return;
                };
                // SAFETY: `c` is a reference to exactly the lanes of one vector.
                unsafe { $store(c.as_mut_ptr(), v) };
            }

            /// # Safety
            /// The CPU must support NEON.
            #[target_feature(enable = "neon")]
            pub(in crate::simd) unsafe fn scale(z: &[$t], y: &mut [$t], a: &mut [$t]) {
                let n = z.len().min(y.len()).min(a.len()) / $l * $l;
                let one = $set(1.0);
                for i in (0..n).step_by($l) {
                    let s = $add(one, ld(rest(z, i)));
                    st(rest_mut(y, i), s);
                    st(rest_mut(a, i), $div(one, s));
                }
                kernel::scale(rest(z, n), rest_mut(y, n), rest_mut(a, n));
            }

            /// # Safety
            /// The CPU must support NEON.
            #[target_feature(enable = "neon")]
            pub(in crate::simd) unsafe fn lambda_term(a: &[$t], term: &mut [$t]) {
                let n = a.len().min(term.len()) / $l * $l;
                for i in (0..n).step_by($l) {
                    let a2 = ld(rest(a, i));
                    let a2 = $mul(a2, a2);
                    st(rest_mut(term, i), $mul(a2, a2));
                }
                kernel::lambda_term(rest(a, n), rest_mut(term, n));
            }

            /// # Safety
            /// The CPU must support NEON.
            #[target_feature(enable = "neon")]
            pub(in crate::simd) unsafe fn scaled_e2(
                or0: $t,
                om0: $t,
                ok0: $t,
                ode0: $t,
                a: &[$t],
                term: &[$t],
                p: &mut [$t],
            ) {
                let n = a.len().min(term.len()).min(p.len()) / $l * $l;
                let (vr, vm, vk, vd) = ($set(or0), $set(om0), $set(ok0), $set(ode0));
                let has_de = ode0 != 0.0;
                for i in (0..n).step_by($l) {
                    let a = ld(rest(a, i));
                    let mut r = $add(vr, $mul(a, $add(vm, $mul(a, vk))));
                    if has_de {
                        r = $add(r, $mul(vd, ld(rest(term, i))));
                    }
                    st(rest_mut(p, i), r);
                }
                kernel::scaled_e2(
                    or0,
                    om0,
                    ok0,
                    ode0,
                    rest(a, n),
                    rest(term, n),
                    rest_mut(p, n),
                );
            }

            /// # Safety
            /// The CPU must support NEON.
            #[target_feature(enable = "neon")]
            pub(in crate::simd) unsafe fn e_value(y: &[$t], p: &[$t], e: &mut [$t]) {
                let n = y.len().min(p.len()).min(e.len()) / $l * $l;
                for i in (0..n).step_by($l) {
                    let y = ld(rest(y, i));
                    st(rest_mut(e, i), $mul($mul(y, y), $sqrt(ld(rest(p, i)))));
                }
                kernel::e_value(rest(y, n), rest(p, n), rest_mut(e, n));
            }

            /// # Safety
            /// The CPU must support NEON.
            #[target_feature(enable = "neon")]
            pub(in crate::simd) unsafe fn inv_e_value(y: &[$t], p: &[$t], e: &mut [$t]) {
                let n = y.len().min(p.len()).min(e.len()) / $l * $l;
                let one = $set(1.0);
                for i in (0..n).step_by($l) {
                    let y = ld(rest(y, i));
                    st(
                        rest_mut(e, i),
                        $div(one, $mul($mul(y, y), $sqrt(ld(rest(p, i))))),
                    );
                }
                kernel::inv_e_value(rest(y, n), rest(p, n), rest_mut(e, n));
            }

            /// # Safety
            /// The CPU must support NEON.
            #[target_feature(enable = "neon")]
            pub(in crate::simd) unsafe fn hubble_value(h0: $t, y: &[$t], p: &[$t], o: &mut [$t]) {
                let n = y.len().min(p.len()).min(o.len()) / $l * $l;
                let h = $set(h0);
                for i in (0..n).step_by($l) {
                    let y = ld(rest(y, i));
                    st(
                        rest_mut(o, i),
                        $mul(h, $mul($mul(y, y), $sqrt(ld(rest(p, i))))),
                    );
                }
                kernel::hubble_value(h0, rest(y, n), rest(p, n), rest_mut(o, n));
            }
        }
    };
}

#[rustfmt::skip]
kernels!(
    double, f64, core::arch::aarch64::float64x2_t, 2,
    vld1q_f64, vst1q_f64, vdupq_n_f64, vmulq_f64, vaddq_f64, vdivq_f64, vsqrtq_f64
);
#[rustfmt::skip]
kernels!(
    single, f32, core::arch::aarch64::float32x4_t, 4,
    vld1q_f32, vst1q_f32, vdupq_n_f32, vmulq_f32, vaddq_f32, vdivq_f32, vsqrtq_f32
);

#[cfg(all(test, feature = "std"))]
mod tests {
    use crate::batch::kernel;

    fn next(s: &mut u64) -> u64 {
        *s ^= *s << 13;
        *s ^= *s >> 7;
        *s ^= *s << 17;
        *s
    }

    fn inputs(n: usize) -> Vec<f64> {
        #[rustfmt::skip]
        let special = [0.0, -0.0, 5e-324, 1e-300, 1e150, 1e154, 1e160, 1.0, 2.5, f64::MAX];
        let mut s = 0x9E37_79B9_7F4A_7C15_u64;
        (0..n)
            .map(|i| match special.get(i) {
                Some(&v) => v,
                None => f64::from_bits(next(&mut s) & 0x7FEF_FFFF_FFFF_FFFF) % 1e6,
            })
            .collect()
    }

    macro_rules! same {
        ($m:ident, $g:ident, $w:ident, $f:ident($($a:expr),*)) => {
            // SAFETY: NEON is part of the aarch64 baseline.
            unsafe { super::$m::$f($($a,)* &mut $g) };
            kernel::$f($($a,)* &mut $w);
            assert_eq!(bits(&$g), bits(&$w));
        };
    }

    macro_rules! compare {
        ($name:ident, $m:ident, $t:ty) => {
            #[test]
            fn $name() {
                let f = <$t as crate::Float>::from_f64;
                let x: Vec<$t> = inputs(100_000).into_iter().map(f).collect();
                let y: Vec<$t> = x.iter().rev().copied().collect();
                for len in (1..=9).chain([100_000]) {
                    let (x, y) = (&x[..len], &y[..len]);
                    let z = || vec![<$t>::default(); len];
                    let (mut g, mut w, mut g2, mut w2) = (z(), z(), z(), z());
                    // SAFETY: NEON is part of the aarch64 baseline.
                    unsafe { super::$m::scale(x, &mut g, &mut g2) };
                    kernel::scale(x, &mut w, &mut w2);
                    assert!(bits(&g) == bits(&w) && bits(&g2) == bits(&w2));
                    for de in [0.0, 0.7] {
                        same!($m, g, w, scaled_e2(1e-4, 0.3, -0.1, de, x, y));
                    }
                    same!($m, g, w, lambda_term(x));
                    same!($m, g, w, e_value(x, y));
                    same!($m, g, w, inv_e_value(x, y));
                    same!($m, g, w, hubble_value(70.0, x, y));
                }
            }
        };
    }

    fn bits<T: Copy + Into<f64>>(v: &[T]) -> Vec<u64> {
        v.iter()
            .map(|&x| {
                let x: f64 = x.into();
                if x.is_nan() { u64::MAX } else { x.to_bits() }
            })
            .collect()
    }

    compare!(double_matches_scalar, double, f64);
    compare!(single_matches_scalar, single, f32);

    #[test]
    fn rest_bounds() {
        let mut v = [1.0, 2.0, 3.0];
        assert_eq!(super::rest(&v, 1), &[2.0, 3.0]);
        assert_eq!((super::rest(&v, 3).len(), super::rest(&v, 4).len()), (0, 0));
        assert_eq!(super::rest_mut(&mut v, 2), &mut [3.0]);
        assert_eq!(super::rest_mut(&mut v, 5).len(), 0);
    }

    #[test]
    fn next_is_xorshift_13_7_17() {
        // Exact 64-bit integer arithmetic of the shift triple (13, 7, 17) from the seed 1;
        // the first value is 1 ^ 1 << 13 = 8193, then 8193 ^ 64 = 8257, then 8257 ^ 8257 << 17.
        let mut s = 1_u64;
        let got = [next(&mut s), next(&mut s), next(&mut s)];
        assert_eq!(
            got,
            [0x4082_2041, 0x1000_4106_0C01_1441, 0x9B1E_842F_6E86_2629]
        );
        assert_eq!(s, got[2]);
    }

    #[test]
    fn inputs_shape() {
        let v = inputs(64);
        assert_eq!(v.len(), 64);
        assert_eq!(inputs(0).len(), 0);
        assert_eq!(bits(&v[..2]), [0, 0x8000_0000_0000_0000]);
        assert_eq!(v[9].to_bits(), f64::MAX.to_bits());
        for &x in &v[10..] {
            assert!(x.is_finite() && x.is_sign_positive() && x < 1e6, "{x:e}");
        }
    }

    #[test]
    fn bits_maps_nan_to_max() {
        let got = bits(&[1.0_f64, 2.0, f64::NAN]);
        assert_eq!(
            got,
            [0x3FF0_0000_0000_0000, 0x4000_0000_0000_0000, u64::MAX]
        );
        assert_eq!(bits(&[-0.0_f32]), [0x8000_0000_0000_0000]);
    }

    #[test]
    fn suffix_helpers_borrow_the_original_storage() {
        // Given distinct elements, every valid suffix must retain its offset and storage.
        let mut values = [11_u64, 23, 47, 89];
        for offset in 0..=values.len() {
            let suffix = super::rest(&values, offset);
            assert_eq!(suffix, values.get(offset..).unwrap());
            assert_eq!(suffix.as_ptr(), values.as_ptr().wrapping_add(offset));
            let original = values.as_mut_ptr().wrapping_add(offset);
            let suffix = super::rest_mut(&mut values, offset);
            assert_eq!(suffix.as_mut_ptr(), original);
            if let Some(first) = suffix.first_mut() {
                *first = 100;
                assert_eq!(values.get(offset), Some(&100));
            }
        }
        assert_eq!(super::rest(&values, usize::MAX), []);
        assert_eq!(super::rest_mut(&mut values, usize::MAX), []);
    }

    #[test]
    fn next_preserves_zero_and_distinguishes_basis_states() {
        // Each xor-shift is an invertible linear map over bits, fixing zero.
        let mut zero = 0;
        assert_eq!(next(&mut zero), 0);
        assert_eq!(zero, 0);
        let mut seen = Vec::new();
        for bit in 0..64 {
            let mut state = 1_u64 << bit;
            let output = next(&mut state);
            assert_eq!(output, state);
            assert_ne!(output, 0);
            assert!(!seen.contains(&output));
            seen.push(output);
        }
    }

    #[test]
    fn inputs_keep_special_bits_and_a_finite_bounded_tail() {
        // Given requested prefixes, preserve signed zero and the smallest subnormal exactly.
        for len in 0..=12 {
            let values = inputs(len);
            assert_eq!(values.len(), len);
            for (value, expected) in values.iter().zip([0, 1_u64 << 63, 1]) {
                assert_eq!(value.to_bits(), expected);
            }
        }
        let values = inputs(1024);
        let tail = values.get(10..).unwrap();
        assert!(tail.iter().all(|x| x.is_finite() && *x >= 0.0 && *x < 1e6));
        assert!(tail.iter().any(|x| *x > 1.0));
        assert!(tail.windows(2).any(|pair| pair.first() != pair.last()));
    }

    #[test]
    fn bits_preserves_order_length_and_ieee_classes() {
        // The adapter must expose discrepancies rather than compare two constant vectors.
        assert_eq!(bits::<f64>(&[]), [] as [u64; 0]);
        assert_eq!(bits::<f32>(&[]), [] as [u64; 0]);
        let expected = [0, 1_u64 << 63, 1, 0x7ff0_0000_0000_0000, u64::MAX];
        let values = expected.map(f64::from_bits);
        assert_eq!(bits(&values), expected);
        assert_eq!(
            bits(&[f32::INFINITY, f32::NEG_INFINITY]),
            [0x7ff0_0000_0000_0000, 0xfff0_0000_0000_0000,]
        );
        assert_eq!(bits(&[f64::from_bits(0x7ff0_0000_0000_0001)]), [u64::MAX]);
    }
}
