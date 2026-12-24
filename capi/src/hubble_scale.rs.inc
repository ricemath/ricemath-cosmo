
/// The Hubble scales depend on `h0` alone. The helper runs `hubble_parameter_propagate` at
/// redshift 0, where `H(0) = h0`, so the checks of the deviations and of the correlation matrix,
/// and the near-limit note, are those of the other model exports. Then it applies the chain rule
/// of `scale = k / h0`: the gradient is `-scale / h0` for `h0` and zero for the other inputs.
fn hubble_scale_propagate<T: Float>(
    c: &Cosmology<T>,
    v: [T; 7],
    s: [T; 7],
    r: Option<[[T; 7]; 7]>,
    plain: fn(&Cosmology<T>) -> T,
) -> Result<Propagated<T, 7>, UncertainError> {
    let mut v8 = [T::ZERO; 8];
    let mut s8 = [T::ZERO; 8];
    v8[..7].copy_from_slice(&v);
    s8[..7].copy_from_slice(&s);
    let r8 = r.map(|m| {
        let mut out = [[T::ZERO; 8]; 8];
        for (dst, row) in out.iter_mut().zip(m.iter()) {
            dst[..7].copy_from_slice(row);
        }
        out[7][7] = T::ONE;
        out
    });
    let h = ricemath_cosmo::hubble::hubble_parameter_propagate(c, v8, s8, r8)?;
    let value = plain(c);
    let slope = -value / v[0];
    let mut gradient = [T::ZERO; 7];
    gradient[0] = slope;
    let mut output = h.output;
    output.value = value;
    output.std_dev = (slope * h.output.std_dev / h.gradient[0]).abs();
    Ok(Propagated { output, gradient })
}

/// Makes the `f64` and the `_f32` propagation export of one Hubble scale.
macro_rules! export_hubble_scale {
    ($name:ident, $name32:ident, $plain:path) => {
        export_hubble_scale!(@one $name, f64, $plain);
        export_hubble_scale!(@one $name32, f32, $plain);
    };
    (@one $name:ident, $t:ty, $plain:path) => {
        #[doc = concat!("Propagates uncertainty through `", stringify!($plain), "`.")]
        ///
        /// # Safety
        ///
        /// Each pointer is null or valid as the header says; `detail` is null, or aligned and
        /// valid for a write of one struct, and does not overlap another argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            params: *const RmCosmoParams<$t>,
            value: *const $t,
            std_dev: *const $t,
            corr: *const $t,
            out_value: *mut $t,
            out_std_dev: *mut $t,
            out_note: *mut i32,
            out_grad: *mut $t,
            detail: *mut RmCosmoErrorDetail,
        ) -> i32 {
            // SAFETY: the caller's contract for each pointer is that of `propagate_call`.
            let result = unsafe {
                propagate_call::<$t, 7>(
                    Some(params),
                    value,
                    std_dev,
                    corr,
                    (out_value, out_std_dev, out_note, out_grad),
                    &MODEL_FIELDS,
                    |c, v, s, r| hubble_scale_propagate(c, v, s, r, $plain),
                )
            };
            // SAFETY: the caller supplies the detail pointer required by `finish`.
            unsafe { finish(result, detail) }
        }
    };
}
export_hubble_scale!(rm_cosmo_hubble_time_propagate, rm_cosmo_hubble_time_propagate_f32, ricemath_cosmo::time::hubble_time);
export_hubble_scale!(rm_cosmo_hubble_distance_propagate, rm_cosmo_hubble_distance_propagate_f32, ricemath_cosmo::transverse::hubble_distance);
