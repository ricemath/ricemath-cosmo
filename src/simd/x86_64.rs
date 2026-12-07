//! AVX2 lane kernels. Same operations in the same order as `batch::kernel`; no FMA.
//!
//! Every kernel is `unsafe` only because it needs the AVX2 flag of the CPU.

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
            use core::arch::x86_64::{$add, $div, $load, $mul, $set, $sqrt, $store};

            #[inline]
            #[target_feature(enable = "avx2")]
            fn ld(c: &[$t]) -> $v {
                let Some(c) = c.first_chunk::<$l>() else {
                    return $set(0.0);
                };
                // SAFETY: `c` is a reference to exactly the lanes of one vector.
                unsafe { $load(c.as_ptr()) }
            }

            #[inline]
            #[target_feature(enable = "avx2")]
            fn st(c: &mut [$t], v: $v) {
                let Some(c) = c.first_chunk_mut::<$l>() else {
                    return;
                };
                // SAFETY: `c` is a reference to exactly the lanes of one vector.
                unsafe { $store(c.as_mut_ptr(), v) };
            }

            /// # Safety
            /// The CPU must support AVX2.
            #[target_feature(enable = "avx2")]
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
            /// The CPU must support AVX2.
            #[target_feature(enable = "avx2")]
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
            /// The CPU must support AVX2.
            #[target_feature(enable = "avx2")]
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
            /// The CPU must support AVX2.
            #[target_feature(enable = "avx2")]
            pub(in crate::simd) unsafe fn e_value(y: &[$t], p: &[$t], e: &mut [$t]) {
                let n = y.len().min(p.len()).min(e.len()) / $l * $l;
                for i in (0..n).step_by($l) {
                    let y = ld(rest(y, i));
                    st(rest_mut(e, i), $mul($mul(y, y), $sqrt(ld(rest(p, i)))));
                }
                kernel::e_value(rest(y, n), rest(p, n), rest_mut(e, n));
            }

            /// # Safety
            /// The CPU must support AVX2.
            #[target_feature(enable = "avx2")]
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
            /// The CPU must support AVX2.
            #[target_feature(enable = "avx2")]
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
    double,
    f64,
    core::arch::x86_64::__m256d,
    4,
    _mm256_loadu_pd,
    _mm256_storeu_pd,
    _mm256_set1_pd,
    _mm256_mul_pd,
    _mm256_add_pd,
    _mm256_div_pd,
    _mm256_sqrt_pd
);
kernels!(
    single,
    f32,
    core::arch::x86_64::__m256,
    8,
    _mm256_loadu_ps,
    _mm256_storeu_ps,
    _mm256_set1_ps,
    _mm256_mul_ps,
    _mm256_add_ps,
    _mm256_div_ps,
    _mm256_sqrt_ps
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
            // SAFETY: AVX2 was detected at the start of the test.
            unsafe { super::$m::$f($($a,)* &mut $g) };
            kernel::$f($($a,)* &mut $w);
            assert_eq!(bits(&$g), bits(&$w));
        };
    }

    macro_rules! compare {
        ($name:ident, $m:ident, $t:ty) => {
            #[test]
            fn $name() {
                if !std::is_x86_feature_detected!("avx2") {
                    std::println!("SKIPPED: no avx2");
                    return;
                }
                let f = <$t as crate::Float>::from_f64;
                let x: Vec<$t> = inputs(100_000).into_iter().map(f).collect();
                let y: Vec<$t> = x.iter().rev().copied().collect();
                for len in (1..=17).chain([100_000]) {
                    let (x, y) = (&x[..len], &y[..len]);
                    let z = || vec![<$t>::default(); len];
                    let (mut g, mut w, mut g2, mut w2) = (z(), z(), z(), z());
                    // SAFETY: AVX2 was detected at the start of the test.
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
                if x.is_nan() {
                    u64::MAX
                } else {
                    x.to_bits()
                }
            })
            .collect()
    }

    /// Inverse of `x ^= x << k` (fixed-point iteration; exact after 64 / k rounds).
    fn unshift_left(y: u64, k: u32) -> u64 {
        (0..64 / k).fold(y, |x, _| y ^ (x << k))
    }

    /// Inverse of `x ^= x >> k`.
    fn unshift_right(y: u64, k: u32) -> u64 {
        (0..64 / k).fold(y, |x, _| y ^ (x >> k))
    }

    // Kills mutants of the helpers: a broken generator, input set or bit map would let the
    // comparison tests above pass on too few or too narrow inputs.
    #[test]
    fn next_is_the_invertible_xorshift_step() {
        let mut s = 0x9E37_79B9_7F4A_7C15_u64;
        for _ in 0..1000 {
            let before = s;
            let out = next(&mut s);
            assert_eq!(out, s);
            assert!(out > 1 && out != before);
            let back = unshift_left(unshift_right(unshift_left(out, 17), 7), 13);
            assert_eq!(back, before);
        }
    }

    #[test]
    fn inputs_have_the_specials_then_bounded_values() {
        let v = inputs(2000);
        assert_eq!(v.len(), 2000);
        assert!(v[1] == 0.0 && v[1].is_sign_negative());
        assert_eq!(v[9].to_bits(), f64::MAX.to_bits());
        let rest = &v[10..];
        assert!(rest.iter().all(|x| x.is_finite() && *x >= 0.0 && *x < 1e6));
        assert!(rest.iter().any(|x| *x >= 1.0));
        let mut b = bits(rest);
        b.sort_unstable();
        b.dedup();
        assert!(b.len() > rest.len() / 2);
    }

    #[test]
    fn bits_maps_each_value_and_nan() {
        let v = [1.0_f64, f64::NAN, -0.0, 2.5];
        let want = [
            1.0_f64.to_bits(),
            u64::MAX,
            (-0.0_f64).to_bits(),
            2.5_f64.to_bits(),
        ];
        assert_eq!(bits(&v), want);
        assert!(bits::<f64>(&[]).is_empty());
    }

    compare!(double_matches_scalar, double, f64);
    compare!(single_matches_scalar, single, f32);
}
