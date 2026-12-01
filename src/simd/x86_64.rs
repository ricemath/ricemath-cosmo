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
        let special = [
            0.0,
            -0.0,
            5e-324,
            1e-300,
            1e150,
            1e154,
            1e160,
            1.0,
            2.5,
            f64::MAX,
        ];
        let mut s = 0x9E37_79B9_7F4A_7C15_u64;
        (0..n)
            .map(|i| match special.get(i) {
                Some(&v) => v,
                None => f64::from_bits(next(&mut s) & 0x7FEF_FFFF_FFFF_FFFF) % 1e6,
            })
            .collect()
    }

    macro_rules! same {
        ($m:ident, $g:ident, $w:ident, $avx:ident($($a:expr),*), $sc:ident($($b:expr),*)) => {
            // SAFETY: AVX2 was detected at the start of the test.
            unsafe { super::$m::$avx($($a),*) };
            kernel::$sc($($b),*);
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
                let x: Vec<$t> = inputs(100_000)
                    .iter()
                    .map(|&v| <$t as crate::Float>::from_f64(v))
                    .collect();
                let y: Vec<$t> = x.iter().rev().copied().collect();
                for len in (1..=17).chain([100_000]) {
                    let (x, y) = (&x[..len], &y[..len]);
                    let z = || vec![<$t>::default(); len];
                    let (mut g, mut w, mut g2, mut w2) = (z(), z(), z(), z());
                    same!(
                        $m,
                        g,
                        w,
                        scale(x, &mut g, &mut g2),
                        scale(x, &mut w, &mut w2)
                    );
                    assert_eq!(bits(&g2), bits(&w2));
                    for de in [0.0, 0.7] {
                        same!(
                            $m,
                            g,
                            w,
                            scaled_e2(1e-4, 0.3, -0.1, de, x, y, &mut g),
                            scaled_e2(1e-4, 0.3, -0.1, de, x, y, &mut w)
                        );
                    }
                    same!($m, g, w, lambda_term(x, &mut g), lambda_term(x, &mut w));
                    same!($m, g, w, e_value(x, y, &mut g), e_value(x, y, &mut w));
                    same!(
                        $m,
                        g,
                        w,
                        inv_e_value(x, y, &mut g),
                        inv_e_value(x, y, &mut w)
                    );
                    same!(
                        $m,
                        g,
                        w,
                        hubble_value(70.0, x, y, &mut g),
                        hubble_value(70.0, x, y, &mut w)
                    );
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
}
