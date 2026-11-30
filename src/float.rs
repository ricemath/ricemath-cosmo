//! The float trait of the crate: the operations that the formulas need, for `f32` and `f64`.
//!
//! Design point C1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// The circle constant pi.
    const PI: Self;
    /// A quiet NaN.
    const NAN: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value.
    fn abs(self) -> Self;
    /// The smaller of two values (`other` when `self` is NaN).
    fn min(self, other: Self) -> Self;
    /// The larger of two values (`other` when `self` is NaN).
    fn max(self, other: Self) -> Self;
    /// The square root (libm).
    fn sqrt(self) -> Self;
    /// The cube root (libm).
    fn cbrt(self) -> Self;
    /// `e` raised to the power `self` (libm).
    fn exp(self) -> Self;
    /// `exp(self) - 1`, exact also for small `self` (libm).
    fn exp_m1(self) -> Self;
    /// The natural logarithm (libm).
    fn ln(self) -> Self;
    /// `ln(1 + self)`, exact also for small `self` (libm).
    fn ln_1p(self) -> Self;
    /// The base-10 logarithm (libm).
    fn log10(self) -> Self;
    /// `self` raised to the power `e` (libm).
    fn powf(self, e: Self) -> Self;
    /// The sine (libm).
    fn sin(self) -> Self;
    /// The cosine (libm).
    fn cos(self) -> Self;
    /// The hyperbolic sine (libm).
    fn sinh(self) -> Self;
    /// The hyperbolic cosine (libm).
    fn cosh(self) -> Self;
    /// The inverse sine (libm).
    fn asin(self) -> Self;
    /// The inverse hyperbolic sine (libm).
    fn asinh(self) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $pi:expr, $sqrt:path, $cbrt:path, $exp:path, $expm1:path, $ln:path,
     $ln1p:path, $log10:path, $pow:path, $sin:path, $cos:path, $sinh:path, $cosh:path,
     $asin:path, $asinh:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const PI: Self = $pi;
            const NAN: Self = <$t>::NAN;
            const EPSILON: Self = <$t>::EPSILON;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                v as $t
            }
            #[inline]
            fn to_f64(self) -> f64 {
                self as f64
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn min(self, other: Self) -> Self {
                if self < other { self } else { other }
            }
            #[inline]
            fn max(self, other: Self) -> Self {
                if self > other { self } else { other }
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn cbrt(self) -> Self {
                $cbrt(self)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn exp_m1(self) -> Self {
                $expm1(self)
            }
            #[inline]
            fn ln(self) -> Self {
                $ln(self)
            }
            #[inline]
            fn ln_1p(self) -> Self {
                $ln1p(self)
            }
            #[inline]
            fn log10(self) -> Self {
                $log10(self)
            }
            #[inline]
            fn powf(self, e: Self) -> Self {
                $pow(self, e)
            }
            #[inline]
            fn sin(self) -> Self {
                $sin(self)
            }
            #[inline]
            fn cos(self) -> Self {
                $cos(self)
            }
            #[inline]
            fn sinh(self) -> Self {
                $sinh(self)
            }
            #[inline]
            fn cosh(self) -> Self {
                $cosh(self)
            }
            #[inline]
            fn asin(self) -> Self {
                $asin(self)
            }
            #[inline]
            fn asinh(self) -> Self {
                $asinh(self)
            }
            #[inline]
            fn is_nan(self) -> bool {
                <$t>::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
        }
    };
}

impl_float!(
    f32,
    u32,
    core::f32::consts::PI,
    libm::sqrtf,
    libm::cbrtf,
    libm::expf,
    libm::expm1f,
    libm::logf,
    libm::log1pf,
    libm::log10f,
    libm::powf,
    libm::sinf,
    libm::cosf,
    libm::sinhf,
    libm::coshf,
    libm::asinf,
    libm::asinhf
);
impl_float!(
    f64,
    u64,
    core::f64::consts::PI,
    libm::sqrt,
    libm::cbrt,
    libm::exp,
    libm::expm1,
    libm::log,
    libm::log1p,
    libm::log10,
    libm::pow,
    libm::sin,
    libm::cos,
    libm::sinh,
    libm::cosh,
    libm::asin,
    libm::asinh
);

#[cfg(test)]
mod tests {
    use super::Float;

    #[test]
    fn libm_functions_are_used() {
        assert_eq!(Float::sqrt(4.0_f64), 2.0);
        assert_eq!(Float::cbrt(27.0_f32), 3.0);
        assert_eq!(Float::powf(2.0_f32, 10.0), 1024.0);
        assert_eq!(Float::log10(1000.0_f64), 3.0);
        assert_eq!(Float::ln(1.0_f64), 0.0);
        assert_eq!(Float::exp(0.0_f32), 1.0);
        assert_eq!(Float::exp_m1(0.0_f64), 0.0);
        assert_eq!(Float::ln_1p(0.0_f64), 0.0);
        assert_eq!(Float::sin(0.0_f64), 0.0);
        assert_eq!(Float::cos(0.0_f32), 1.0);
        assert_eq!(Float::sinh(0.0_f64), 0.0);
        assert_eq!(Float::cosh(0.0_f32), 1.0);
        assert_eq!(Float::asin(0.0_f64), 0.0);
        assert_eq!(Float::asinh(0.0_f32), 0.0);
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::abs(-2.5_f32), 2.5);
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert_eq!(<f32 as Float>::from_f64(0.1), 0.1_f32);
        assert_eq!(Float::to_f64(0.5_f32), 0.5);
        assert!(Float::is_nan(f64::NAN));
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f64 as Float>::TWO * <f64 as Float>::HALF, 1.0);
        assert_eq!(<f64 as Float>::PI, core::f64::consts::PI);
        assert_eq!(Float::min(1.0_f64, 2.0), 1.0);
        assert_eq!(Float::max(1.0_f32, 2.0), 2.0);
    }
}
