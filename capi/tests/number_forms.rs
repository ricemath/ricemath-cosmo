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

#[test]
fn reduced_integers_and_error_details_are_checked() {
    let mut out = -7.0;
    // SAFETY: the detail contains only integers, floats and byte arrays.
    let mut detail: RmCosmoErrorDetail = unsafe { core::mem::zeroed() };
    for (num, den) in [
        (9_007_199_254_740_993, 1),
        (-9_007_199_254_740_993, -1),
        (18_014_398_509_481_986, 2),
        (1, 0),
    ] {
        // SAFETY: output and detail are valid and disjoint.
        let code = unsafe {
            rm_cosmo_drag_redshift_eh98_ratio(
                RmRatio { num, den },
                RmRatio { num: 1, den: 1 },
                &raw mut out,
                &raw mut detail,
            )
        };
        assert_eq!(code, RM_COSMO_INVALID_INPUT + 256);
        assert_eq!(detail.code, code);
        assert_eq!(out, -7.0);
        assert_ne!(detail.reason[0], 0);
        assert_eq!(detail.set, 0);
    }
}

#[test]
fn single_precision_overflow_preserves_output() {
    let params = RmCosmoParams {
        h0: 70.0,
        om0: 0.3,
        ode0: 0.0,
        t_cmb0: 0.0,
        n_eff: 0.0,
        w0: 0.0,
        wa: 0.0,
        kind: RM_COSMO_KIND_FLAT,
        dark_energy: RM_COSMO_DE_LAMBDA,
    };
    let mut out = -7.0_f32;
    // SAFETY: params and out are valid and disjoint; null detail is allowed.
    let code = unsafe {
        rm_cosmo_luminosity_erg_s_f32(&raw const params, 1.0, 1e30, &raw mut out, ptr::null_mut())
    };
    assert_eq!(rm_cosmo_error_kind(code), RM_COSMO_NO_VALUE);
    assert_eq!(out, -7.0);
    // SAFETY: out is valid and null detail is allowed; the core checks the infinite input.
    let code = unsafe {
        rm_cosmo_recombination_redshift_hs96_f32(f32::INFINITY, 1.0, &raw mut out, ptr::null_mut())
    };
    assert_eq!(rm_cosmo_error_kind(code), RM_COSMO_INVALID_INPUT);
    assert_eq!(out, -7.0);
}

#[test]
fn coverage_detects_a_deleted_declaration() {
    use std::{fs, path::PathBuf, process::Command};
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf();
    let temporary = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("c-number-forms-coverage");
    let files = [
        "tools/gen_c_number_forms.py",
        "docs/number-forms.tsv",
        "capi/include/ricemath_cosmo.h",
        "capi/src/number_forms.rs.inc",
        "capi/tests/number_forms_generated.rs",
        "docs/c-number-form-exceptions.md",
    ];
    for file in files {
        let target = temporary.join(file);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::copy(root.join(file), target).unwrap();
    }
    let check = || {
        Command::new("python3")
            .args(["-I", "tools/gen_c_number_forms.py", "--check"])
            .current_dir(&temporary)
            .output()
            .unwrap()
    };
    let initial = check();
    assert!(
        initial.status.success(),
        "{}",
        String::from_utf8_lossy(&initial.stderr)
    );
    let header = temporary.join("capi/include/ricemath_cosmo.h");
    let contents = fs::read_to_string(&header).unwrap();
    let removed = contents
        .lines()
        .filter(|line| !line.contains("int32_t rm_cosmo_age_ratio("))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    fs::write(header, removed).unwrap();
    let broken = check();
    assert!(!broken.status.success());
    assert!(String::from_utf8_lossy(&broken.stderr).contains("ricemath_cosmo.h"));
}
