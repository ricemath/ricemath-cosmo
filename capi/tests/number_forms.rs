//! Number-form coverage and checked conversion at the C boundary.

use core::ptr;
use ricemath_cosmo_capi::*;

#[test]
fn rounded_inputs_reject_lost_integers_and_zero_denominators() {
    let mut out = -7.0;
    // SAFETY: out is valid and disjoint; null detail is supported.
    let code = unsafe {
        rm_cosmo_recombination_redshift_hs96_i64(
            9_007_199_254_740_993,
            1,
            &raw mut out,
            ptr::null_mut(),
        )
    };
    assert_eq!(rm_cosmo_error_kind(code), RM_COSMO_INVALID_INPUT);
    assert_eq!(out, -7.0);
    // SAFETY: out is valid and disjoint; null detail is supported.
    let code = unsafe {
        rm_cosmo_recombination_redshift_hs96_ratio(
            RmRatio { num: 1, den: 0 },
            RmRatio { num: 1, den: 1 },
            &raw mut out,
            ptr::null_mut(),
        )
    };
    assert_eq!(rm_cosmo_error_kind(code), RM_COSMO_INVALID_INPUT);
    assert_eq!(out, -7.0);
}
