//! Lane kernels: AVX2 when the CPU has it (run time), NEON on aarch64 (compile time), else scalar.
//!
//! The scalar kernels of `batch::kernel` are the bit-exact reference. This is the one module
//! of the crate that holds unsafe code (see `x86_64`).

use crate::batch::kernel;

#[cfg(target_arch = "x86_64")]
mod x86_64;

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
mod aarch64;

/// True when the NEON kernels run (compile-time baseline of aarch64). With `std`,
/// `RICEMATH_COSMO_BATCH_KERNEL=scalar` forces the scalar kernels.
fn neon() -> bool {
    #[cfg(not(all(target_arch = "aarch64", target_feature = "neon")))]
    {
        false
    }
    #[cfg(all(target_arch = "aarch64", target_feature = "neon", feature = "std"))]
    {
        static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ON.get_or_init(|| {
            !std::env::var("RICEMATH_COSMO_BATCH_KERNEL").is_ok_and(|v| v == "scalar")
        })
    }
    #[cfg(all(target_arch = "aarch64", target_feature = "neon", not(feature = "std")))]
    {
        true
    }
}

/// True when the AVX2 kernels run. Detected once; `RICEMATH_COSMO_BATCH_KERNEL=scalar` forces
/// the scalar kernels.
fn avx2() -> bool {
    #[cfg(not(target_arch = "x86_64"))]
    {
        false
    }
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    {
        static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ON.get_or_init(|| {
            let forced = std::env::var("RICEMATH_COSMO_BATCH_KERNEL").is_ok_and(|v| v == "scalar");
            !forced && std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma")
        })
    }
    #[cfg(all(target_arch = "x86_64", not(feature = "std")))]
    {
        cfg!(target_feature = "avx2")
    }
}

/// Name of the kernel set in use.
pub(crate) fn kernel_name() -> &'static str {
    if avx2() {
        "x86-64-v3 avx2"
    } else if neon() {
        "aarch64 neon"
    } else {
        "scalar"
    }
}

macro_rules! entry {
    ($m:ident, $name:ident, $($a:ident: $at:ty),*) => {
        pub(crate) fn $name($($a: $at),*) {
            if avx2() {
                #[cfg(target_arch = "x86_64")]
                {
                    // SAFETY: `avx2()` is true only when the CPU or the build has AVX2.
                    unsafe { super::x86_64::$m::$name($($a),*) };
                    return;
                }
            }
            if neon() {
                #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
                {
                    // SAFETY: `neon()` is true only when NEON is in the build baseline.
                    unsafe { super::aarch64::$m::$name($($a),*) };
                    return;
                }
            }
            kernel::$name($($a),*);
        }
    };
}

macro_rules! entries {
    ($m:ident, $t:ty) => {
        pub(crate) mod $m {
            use super::{avx2, kernel, neon};
            entry!($m, scale, z: &[$t], y: &mut [$t], a: &mut [$t]);
            entry!($m, lambda_term, a: &[$t], term: &mut [$t]);
            entry!($m, scaled_e2, or0: $t, om0: $t, ok0: $t, ode0: $t, a: &[$t], term: &[$t],
                   p: &mut [$t]);
            entry!($m, e_value, y: &[$t], p: &[$t], e: &mut [$t]);
            entry!($m, inv_e_value, y: &[$t], p: &[$t], e: &mut [$t]);
            entry!($m, hubble_value, h0: $t, y: &[$t], p: &[$t], out: &mut [$t]);
        }
    };
}

entries!(double, f64);
entries!(single, f32);
