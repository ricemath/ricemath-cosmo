#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};

    fn inputs(curved: bool) -> Vec<f64> {
        vec![f64::from(curved), if curved { 2.0 } else { 0.0 }, 70.0, 0.3, 0.6, 2.725, 3.046, -0.9, 0.1]
    }

    fn bits<T: Float>(curved: bool) {
        let a = inputs(curved);
        let t = T::from_f64;
        let de = if curved { DarkEnergy::W0Wa { w0: t(-0.9), wa: t(0.1) } } else { DarkEnergy::Lambda };
        let rad = Radiation::new(t(2.725), t(3.046));
        let c = if curved { Cosmology::new(t(70.0), t(0.3), t(0.6), de, rad) } else { Cosmology::flat(t(70.0), t(0.3), de, rad) }.unwrap();
        // Independent core calls in fixture order, with distinct endpoints for binary calls.
        let expected = [
            ricemath_cosmo::age(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::angular_diameter_distance(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::angular_diameter_distance_between(&c, t(0.25), t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::comoving_distance(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::comoving_distance_between(&c, t(0.25), t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::comoving_kpc_per_arcmin(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::comoving_volume(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::critical_density(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::dark_energy_density_scale(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::dark_energy_w(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::differential_comoving_volume(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::distance_modulus(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::e_function(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::hubble_distance(&c).unwrap().to_f64(),
            ricemath_cosmo::hubble_parameter(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::hubble_time(&c).unwrap().to_f64(),
            ricemath_cosmo::inv_e_function(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::lookback_time(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::luminosity_distance(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::omega_curvature(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::omega_dark_energy(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::omega_matter(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::omega_neutrino(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::omega_photon(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::proper_kpc_per_arcmin(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::transverse_comoving_distance(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::redshift_at_age(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::redshift_at_comoving_distance(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::redshift_at_distance_modulus(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::redshift_at_lookback_time(&c, t(1.0)).unwrap().to_f64(),
            ricemath_cosmo::redshift_at_luminosity_distance(&c, t(1.0)).unwrap().to_f64(),
        ];
        let model = [c.h0(), c.om0(), c.ode0(), c.ogamma0(), c.onu0(), c.or0(), c.ok0()];
        for number in 0..32 {
            let mut args = a.clone();
            match number { 0 | 14 | 16 => (), 3 | 5 => args.extend([0.25, 1.0]), _ => args.push(1.0) }
            let mut out = vec![99.0];
            call::<T>(number, &args, &mut out).unwrap();
            let want: Vec<f64> = if number == 0 { model.map(Float::to_f64).into_iter().chain([f64::from(!curved)]).collect() } else { vec![expected[number as usize - 1]] };
            assert_eq!(out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(), want.iter().map(|x| x.to_bits()).collect::<Vec<_>>(), "{number}");
            STATE.with_borrow_mut(|s| s.args = args);
            assert_eq!(run::<T>(number), 0);
            STATE.with_borrow(|s| { assert_eq!(s.out, want); assert_eq!(s.error, CLEAR); });
        }
    }

    #[test]
    fn all_calls_match_core_bits() {
        for curved in [false, true] { bits::<f64>(curved); bits::<f32>(curved); }
    }

    #[test]
    fn errors_clear_results_and_success_clears_record() {
        let mut cases = vec![(32, inputs(false), 100), (1, { let mut a = inputs(false); a.extend([1.0, 2.0]); a }, 100)];
        for (index, value) in [(0, 1.5), (1, 300.0), (0, f64::NAN), (1, f64::INFINITY), (0, -1.0)] {
            let mut a = inputs(false); a[index] = value; a.push(1.0); cases.push((13, a, 100));
        }
        let mut a = inputs(false); a[2] = -70.0; a.push(1.0); cases.push((13, a, 1));
        a = inputs(false); a.push(0.0); cases.push((12, a, 2));
        cases.push((13, vec![], 100));
        for (number, args, status) in cases {
            let mut out = vec![123.0];
            let fault = call::<f64>(number, &args, &mut out).unwrap_err();
            assert!(out.is_empty());
            STATE.with_borrow_mut(|s| { s.args = args; s.out = vec![123.0]; });
            assert_eq!(run::<f64>(number), status);
            STATE.with_borrow(|s| {
                assert!(s.out.is_empty()); assert_eq!(s.error.status, status);
                match fault {
                    Fault::Core(e) => { assert_eq!(s.error, error_record(&e)); if status == 1 { assert_eq!(&s.error.name[..3], &[104, 48, 0]); } }
                    Fault::BadCall(reason) => assert_eq!(s.error.reason.iter().take_while(|&&b| b != 0).map(|&b| b as u8).collect::<Vec<_>>(), reason.as_bytes()),
                }
            });
        }
        args_ptr(9);
        STATE.with_borrow(|s| assert_eq!(s.args, vec![0.0; 9]));
        STATE.with_borrow_mut(|s| s.args = inputs(false));
        assert_eq!(rm_cosmo_wasm_call(0), 0);
        assert_eq!(rm_cosmo_wasm_call_f32(0), 0);
        assert_eq!(rm_cosmo_wasm_result_len(), 8);
        STATE.with_borrow(|s| assert_eq!(s.error, CLEAR));
    }

    #[test]
    fn names_metadata_and_record_layout() {
        let source = include_str!("../../tests/fixtures.rs");
        let mut expected = vec!["model"];
        for array in ["values", "inverse"] {
            let section = source.split(&format!("let {array} = [")).nth(1).unwrap().split("];").next().unwrap();
            expected.extend(section.lines().filter_map(|line| line.trim().strip_prefix('"').and_then(|s| s.split('"').next())));
        }
        assert_eq!(FUNCTION_NAMES.map(|s| s.to_str().unwrap()).as_slice(), expected);
        assert_eq!(rm_cosmo_wasm_function_count(), 32);
        for (i, name) in FUNCTION_NAMES.iter().enumerate() { assert_eq!(rm_cosmo_wasm_function_name(i as u32), name.as_ptr() as usize as u32); }
        assert_eq!(rm_cosmo_wasm_function_name(32), 0);
        assert_eq!(rm_cosmo_wasm_status_name(100), c"bad_call".as_ptr() as usize as u32);
        for status in 0..=7 { assert_eq!(rm_cosmo_wasm_status_name(status), ricemath_cosmo_capi::rm_cosmo_status_name(status) as usize as u32); }
        // SAFETY: the C boundary returns a static, zero-terminated version text.
        let version = unsafe { CStr::from_ptr(ricemath_cosmo_capi::rm_cosmo_version()) };
        assert_eq!(version.to_str().unwrap(), ricemath_cosmo::VERSION);
        assert_eq!(rm_cosmo_wasm_version(), version.as_ptr() as usize as u32);
        assert_eq!(core::mem::size_of::<RmCosmoError>(), 128);
        assert_eq!(core::mem::offset_of!(RmCosmoError, name), 4);
        assert_eq!(core::mem::offset_of!(RmCosmoError, reason), 32);
    }
}
