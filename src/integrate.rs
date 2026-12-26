//! The integration rule of the crate: an 8-point Gauss-Legendre rule on sub-intervals, with
//! bisection where the rule is not exact enough. No allocation: a fixed stack.
//!
//! Design point C6 (`PLAN.md`). The rule for one interval `[a, b]` with the middle `m`:
//!
//! 1. `whole` is the 8-point rule on `[a, b]`; `halves` is the sum of the 8-point rules on
//!    `[a, m]` and `[m, b]`; `err = |halves - whole|`.
//! 2. The interval is accepted with the value `halves` when `err <= tol * |halves|`, or when
//!    `err <= eps * |first| * (b - a) / (hi - lo)`, where `eps` is the machine epsilon and
//!    `first` is `halves` of the full interval `[lo, hi]`.
//! 3. Else the two halves are examined in the same way, the left half first.
//!
//! `tol` is `2^-39` for `f64` and `2^-17` for `f32`. The error of `halves` is much smaller
//! than `err` (for a smooth integrand about `err / 2^16`), so the result has an error of a
//! few units of the machine epsilon. Limits: the stack holds at most [`MAX_DEPTH`] `+ 1`
//! intervals that wait (an end point where the rule does not converge fills it), one call
//! examines at most [`MAX_INTERVALS`] intervals, and an interval with no float value
//! between its ends is not bisected; at a limit the result is [`Error::NoConvergence`].
//! An integrand value that is not finite gives [`Error::NoValue`].

use crate::error::Error;
use crate::float::Float;
use crate::gauss_nodes::{GL8_W, GL8_X};

/// The stack of the rule holds `MAX_DEPTH + 1` intervals. A bisection towards the lower end
/// of an interval adds one waiting interval for each level, so this is also the largest
/// number of bisections towards a lower end.
pub(crate) const MAX_DEPTH: usize = 30;

/// The largest number of intervals that one call examines (each one costs 16 integrand
/// values).
pub(crate) const MAX_INTERVALS: u32 = 250;

/// The tolerance `tol` of the rule: `2^-39` (`f64`) or `2^-17` (`f32`).
pub(crate) fn tolerance<T: Float>() -> T {
    if T::MANTISSA_DIGITS == 53 {
        T::from_f64(1.0 / 549_755_813_888.0)
    } else {
        T::from_f64(1.0 / 131_072.0)
    }
}

/// The 8-point Gauss-Legendre rule on `[a, b]`.
fn gl8<T: Float, F: Fn(T) -> T>(f: &F, a: T, b: T) -> T {
    let center = T::HALF * (a + b);
    let half = T::HALF * (b - a);
    let mut sum = T::ZERO;
    for (x, w) in GL8_X.iter().zip(GL8_W.iter()) {
        let d = half * T::from_f64(*x);
        sum = sum + T::from_f64(*w) * (f(center - d) + f(center + d));
    }
    sum * half
}

/// Whether the rule on the four quarters of `[a, b]` agrees with `halves` to `tol`.
fn confirmed<T: Float, F: Fn(T) -> T>(f: &F, a: T, m: T, b: T, halves: T, tol: T) -> bool {
    let (ql, qr) = (T::HALF * (a + m), T::HALF * (m + b));
    let quarters = gl8(f, a, ql) + gl8(f, ql, m) + gl8(f, m, qr) + gl8(f, qr, b);
    (quarters - halves).abs() <= tol * halves.abs()
}

/// The integral of `f` over `[lo, hi]` (`lo <= hi`, both finite) by the rule of this module.
///
/// `lo == hi` gives exactly 0 with no call of `f`.
///
/// # Errors
///
/// - [`Error::NoValue`]: a value of `f` is NaN or infinite.
/// - [`Error::NoConvergence`]: a limit of the rule was reached.
pub(crate) fn integrate<T: Float, F: Fn(T) -> T>(f: F, lo: T, hi: T) -> Result<T, Error> {
    if lo == hi {
        return Ok(T::ZERO);
    }
    let tol = tolerance::<T>();
    let width = hi - lo;
    let mut stack = [(T::ZERO, T::ZERO, T::ZERO); MAX_DEPTH + 1];
    stack[0] = (lo, hi, gl8(&f, lo, hi));
    let mut len = 1;
    let mut intervals = 0_u32;
    let mut first = T::ZERO;
    let mut total = T::ZERO;
    while len > 0 {
        if intervals >= MAX_INTERVALS {
            return Err(Error::NoConvergence {
                reason: "the integration rule reached its bisection or interval limit",
            });
        }
        len -= 1;
        let &(a, b, whole) = stack.get(len).ok_or(Error::NoConvergence {
            reason: "the integration rule reached its bisection or interval limit",
        })?;
        let m = T::HALF * (a + b);
        let left = gl8(&f, a, m);
        let right = gl8(&f, m, b);
        let halves = left + right;
        if !halves.is_finite() || !whole.is_finite() {
            return Err(Error::NoValue {
                reason: "the integrand is not finite inside the interval",
            });
        }
        if intervals == 0 {
            first = halves.abs();
        }
        intervals += 1;
        let err = (halves - whole).abs();
        // The absolute budget cannot assume the high-order error reduction of a smooth
        // integrand: fractional-power endpoints can have much slower convergence.
        let small = err <= tol * halves.abs() || err <= T::EPSILON * first * ((b - a) / width);
        // `whole` and `halves` can carry nearly the same error, so `err` is small by
        // coincidence. For the full interval, the rule on its four quarters must agree
        // with `halves` to the same tolerance; the value stays `halves` when it does.
        if small && (intervals > 1 || confirmed(&f, a, m, b, halves, tol)) {
            total = total + halves;
            continue;
        }
        if len + 2 > stack.len() || intervals >= MAX_INTERVALS || m <= a || m >= b {
            return Err(Error::NoConvergence {
                reason: "the integration rule reached its bisection or interval limit",
            });
        }
        *stack.get_mut(len).ok_or(Error::NoConvergence {
            reason: "the integration rule reached its bisection or interval limit",
        })? = (m, b, right);
        *stack.get_mut(len + 1).ok_or(Error::NoConvergence {
            reason: "the integration rule reached its bisection or interval limit",
        })? = (a, m, left);
        len += 2;
    }
    Ok(total)
}

/// The integral of `f` over `[0, hi]` where `f(s)` behaves like `s^beta` at 0 with
/// `-1 < beta < 0` (a convergent but singular end point). The change of variable
/// `s = u^k` with `k = 1 / (beta + 1)` turns the integrand into `k * g(s)` with `g` finite
/// at 0, so the rule converges. Errors are those of [`integrate`].
pub(crate) fn integrate_power_tail<T: Float, F: Fn(T) -> T>(
    f: F,
    hi: T,
    beta: T,
) -> Result<T, Error> {
    let k = T::ONE / (beta + T::ONE);
    let inv_k = beta + T::ONE;
    integrate(
        |u| {
            let s = u.powf(k);
            // Below `s_c` the integrand is the power law `f(s_c) (s / s_c)^beta` to far better
            // than the type's precision, and `s * s` may underflow. With `s = u^k` the
            // factor `s^beta u^(k - 1)` is exactly 1, so the integrand is a constant.
            // For `f32`, `P(s^2)` (a power up to `s^8`) must stay a normal number at `s_c`.
            let s_c = T::from_f64(if T::MANTISSA_DIGITS == 53 {
                1e-15
            } else {
                1e-4
            });
            if s < s_c {
                f(s_c) * k / s_c.powf(beta)
            } else {
                f(s) * k * u.powf(k - T::ONE)
            }
        },
        T::ZERO,
        hi.powf(inv_k),
    )
}

#[cfg(test)]
mod tests {
    use super::{MAX_INTERVALS, integrate, tolerance};
    use crate::error::Error;
    use crate::float::Float;

    fn close<T: Float>(y: T, want: f64, k: f64) -> bool {
        Float::abs(y.to_f64() - want) <= k * T::EPSILON.to_f64() * Float::abs(want)
    }

    #[test]
    fn tolerances_are_powers_of_two() {
        assert_eq!(tolerance::<f64>(), libm::pow(2.0, -39.0));
        assert_eq!(tolerance::<f32>(), libm::powf(2.0, -17.0));
    }

    #[test]
    fn polynomials_of_degree_15_are_exact_in_one_step() {
        // The integral of 16 x^15 over [0, 1] is 1; of x^3 over [-1, 2] it is 15/4.
        let y = integrate(|x: f64| 16.0 * libm::pow(x, 15.0), 0.0, 1.0).unwrap();
        assert!(close(y, 1.0, 8.0), "{y}");
        let y = integrate(|x: f32| x * x * x, -1.0, 2.0).unwrap();
        assert!(close(y, 3.75, 8.0), "{y}");
    }

    #[test]
    fn smooth_integrands_reach_a_few_epsilon() {
        // exp over [0, 10], 1 / (1 + x^2) over [0, 50], exp(-x) over [0, 30].
        let want = libm::expm1(10.0);
        assert!(close(
            integrate(|x: f64| libm::exp(x), 0.0, 10.0).unwrap(),
            want,
            8.0
        ));
        assert!(close(
            integrate(|x: f32| libm::expf(x), 0.0, 10.0).unwrap(),
            want,
            8.0
        ));
        let want = libm::atan(50.0);
        assert!(close(
            integrate(|x: f64| 1.0 / (1.0 + x * x), 0.0, 50.0).unwrap(),
            want,
            8.0
        ));
        assert!(close(
            integrate(|x: f32| 1.0 / (1.0 + x * x), 0.0, 50.0).unwrap(),
            want,
            8.0
        ));
        let want = -libm::expm1(-30.0);
        assert!(close(
            integrate(|x: f64| libm::exp(-x), 0.0, 30.0).unwrap(),
            want,
            8.0
        ));
    }

    #[test]
    fn a_small_interval_keeps_its_relative_accuracy() {
        let y = integrate(|x: f64| 1.0 / (1.0 + x), 0.0, 1e-9).unwrap();
        assert!(close(y, libm::log1p(1e-9), 4.0), "{y}");
        let y = integrate(|x: f32| 1.0 / (1.0 + x), 0.0, 1e-6).unwrap();
        assert!(close(y, libm::log1p(f64::from(1e-6_f32)), 4.0), "{y}");
    }

    #[test]
    fn an_end_point_with_a_fractional_power_converges() {
        // The integral of x^2.5 over [0, 1] is 2/7 (the second accept rule ends the bisection).
        let y = integrate(|x: f64| x * x * libm::sqrt(x), 0.0, 1.0).unwrap();
        assert!(Float::abs(y - 2.0 / 7.0) < 1e-13, "{y}");
    }

    #[test]
    fn comoving_distance_reaches_a_few_epsilon_for_decaying_integrands() {
        use crate::distance::comoving_distance;
        use crate::model::{Cosmology, DarkEnergy, Radiation};

        // Given a flat, pure constant-w model, E(z) = (1+z)^(3(1+w)/2).
        // When integrating to z, then compare to the analytic antiderivative.
        for w in [0.0, 1.0, 5.0, 10.0, 20.0] {
            let c = Cosmology::flat(70.0_f64, 0.0, DarkEnergy::ConstantW { w }, Radiation::NONE)
                .unwrap();
            let exponent = -(1.0 + 3.0 * w) / 2.0;
            for z in [1.0_f64, 10.0, 100.0, 1100.0] {
                let want =
                    c.hubble_distance_mpc() * libm::expm1(exponent * libm::log1p(z)) / exponent;
                let y = comoving_distance(&c, z).unwrap();
                assert!(close(y, want, 8.0), "w={w}, z={z}: {y}, want={want}");
            }
        }
    }

    #[test]
    fn absolute_acceptance_reaches_a_few_epsilon() {
        // Given a fractional-power endpoint, when the absolute clause ends refinement,
        // then the integral must still meet the few-eps bound of C6.
        for power in [1.5, 2.5, 3.5] {
            let y = integrate(|x: f64| libm::pow(x, power), 0.0, 1.0).unwrap();
            assert!(close(y, 1.0 / (power + 1.0), 8.0), "power={power}: {y}");
        }
    }

    #[test]
    fn empty_interval_and_errors() {
        assert_eq!(integrate(|_: f64| f64::NAN, 2.0, 2.0), Ok(0.0));
        assert!(matches!(
            integrate(|x: f64| if x > 0.5 { f64::NAN } else { 1.0 }, 0.0, 1.0),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            integrate(|x: f64| 1.0 / x, 0.0, 1.0),
            Err(Error::NoConvergence { .. } | Error::NoValue { .. })
        ));
        // A singular lower end fills the stack: the rule stops at its limit.
        assert!(matches!(
            integrate(|x: f64| 1.0 / (x * x), 0.0, 1.0),
            Err(Error::NoConvergence { .. })
        ));
        // A step function: the rule bisects down to the float resolution at the step. The
        // work stays inside the limit, and a value, when there is one, is correct.
        let calls = core::cell::Cell::new(0_u32);
        let r = integrate(
            |x: f64| {
                calls.set(calls.get() + 1);
                if x < 1.0 / 3.0 { 0.0 } else { 1.0 }
            },
            0.0,
            1.0,
        );
        assert!(calls.get() <= 16 * MAX_INTERVALS + 8);
        if let Ok(v) = r {
            assert!(Float::abs(v - 2.0 / 3.0) < 1e-12, "{v}");
        }
    }

    #[test]
    fn singular_endpoint_stops_at_the_exact_stack_capacity() {
        // Given a divergent endpoint, when refinement fills the stack, then stop at C6's limit.
        let calls = core::cell::Cell::new(0_u32);
        let result = integrate(
            |x: f64| {
                calls.set(calls.get() + 1);
                1.0 / (x * x)
            },
            0.0,
            1.0,
        );
        assert!(matches!(result, Err(Error::NoConvergence { .. })));
        assert_eq!(calls.get(), 8 + 16 * 31);
    }

    #[test]
    fn nonfinite_whole_or_halves_is_rejected_before_refinement() {
        // Given a nonfinite sample in either rule, when integrated, then reject after 24 calls.
        for bad in [0_u32, 8] {
            let calls = core::cell::Cell::new(0_u32);
            let result = integrate(
                |_: f64| {
                    let i = calls.get();
                    calls.set(i + 1);
                    if i == bad { f64::INFINITY } else { 1.0 }
                },
                0.0,
                1.0,
            );
            assert!(matches!(result, Err(Error::NoValue { .. })));
            assert_eq!(calls.get(), 24);
        }
    }

    #[test]
    fn absolute_budget_accepts_equality_and_rejects_twice_the_budget() {
        // Controlled rule samples isolate the absolute acceptance boundary after one split.
        // Given a unit first estimate on [1, 2], when the last error equals epsilon/2,
        // then accept; twice that error must request another rule evaluation.
        for (delta, accepted) in [(0.5 * f64::EPSILON, true), (f64::EPSILON, false)] {
            let calls = core::cell::Cell::new(0_u32);
            let result = integrate(
                |_: f64| {
                    let group = calls.get() / 8;
                    calls.set(calls.get() + 1);
                    match group {
                        0 | 2 => 0.0,
                        1 | 3 | 4 => 2.0,
                        5 | 6 => 2.0 * delta,
                        _ => f64::NAN,
                    }
                },
                1.0,
                2.0,
            );
            if accepted {
                assert!(result.is_ok());
                assert_eq!(calls.get(), 56);
            } else {
                assert!(matches!(result, Err(Error::NoValue { .. })));
                assert_eq!(calls.get(), 72);
            }
        }
    }

    #[test]
    fn adjacent_endpoints_stop_before_another_bisection() {
        // Given either midpoint rounding direction, when an interval cannot split,
        // then report the limit after the first pair of half rules.
        for bits in [1.0_f32.to_bits(), 1.0_f32.to_bits() + 1] {
            let calls = core::cell::Cell::new(0_u32);
            let result = integrate(
                |_: f32| {
                    let i = calls.get();
                    calls.set(i + 1);
                    if i < 8 { 0.0 } else { 1.0 }
                },
                f32::from_bits(bits),
                f32::from_bits(bits + 1),
            );
            assert!(matches!(result, Err(Error::NoConvergence { .. })));
            assert_eq!(calls.get(), 24);
        }
    }

    #[test]
    fn oscillations_stop_at_the_interval_limit() {
        // Given unresolved oscillations, when the interval limit is reached,
        // then stop even if the final interval was accepted with work still pending.
        let calls = core::cell::Cell::new(0_u32);
        let result = integrate(
            |x: f64| {
                calls.set(calls.get() + 1);
                if calls.get() > 8 + 16 * MAX_INTERVALS {
                    f64::NAN
                } else {
                    libm::sin(1e6 * x)
                }
            },
            0.0,
            1.0,
        );
        assert!(matches!(result, Err(Error::NoConvergence { .. })));
        assert_eq!(calls.get(), 8 + 16 * MAX_INTERVALS);
    }
}
