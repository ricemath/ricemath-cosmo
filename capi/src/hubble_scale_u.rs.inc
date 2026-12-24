/// Makes the `f64` and the `_f32` measured export of one Hubble scale (independent inputs).
macro_rules! export_hubble_scale_u {
    ($name:ident, $name32:ident, $plain:path) => {
        export_hubble_scale_u!(@one $name, f64, $plain);
        export_hubble_scale_u!(@one $name32, f32, $plain);
    };
    (@one $name:ident, $t:ty, $plain:path) => {
        #[doc = concat!("Measured form of `", stringify!($plain), "`; independent inputs.")]
        ///
        /// # Safety
        ///
        /// Each pointer is null or valid as the header says; `detail` is null, or aligned and
        /// valid for a write of one struct, and does not overlap another argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            params: *const RmCosmoParamsU<$t>,
            out: *mut RmMeasuredOut<$t>,
            detail: *mut RmCosmoErrorDetail,
        ) -> i32 {
            // SAFETY: the caller's contract for each pointer is that of `measured_call`.
            let result = unsafe {
                measured_call::<$t, 7>(
                    Some(params),
                    &[],
                    out,
                    &[],
                    |c, v, s, r| hubble_scale_propagate(c, v, s, r, $plain),
                )
            };
            // SAFETY: the caller supplies the detail pointer required by `finish`.
            unsafe { finish(result, detail) }
        }
    };
}
export_hubble_scale_u!(rm_cosmo_hubble_time_u, rm_cosmo_hubble_time_f32_u, ricemath_cosmo::time::hubble_time);
export_hubble_scale_u!(rm_cosmo_hubble_distance_u, rm_cosmo_hubble_distance_f32_u, ricemath_cosmo::transverse::hubble_distance);
