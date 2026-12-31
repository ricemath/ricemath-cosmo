//! The settings record through the C calls: the config cases of `tests/settings.rs`.

use core::ffi::{CStr, c_void};
use core::ptr;
use std::ffi::CString;

use ricemath_cosmo::settings::{Settings, comoving_distance_with};
use ricemath_cosmo_capi::*;

struct Block(Vec<u64>);
impl Block {
    fn new() -> Self {
        assert!(rm_cosmo_settings_align() <= 8);
        let mut v = vec![0_u64; rm_cosmo_settings_size().div_ceil(8)];
        // SAFETY: the pointers are valid for the call.
        let st = unsafe { rm_cosmo_settings_default(v.as_mut_ptr().cast()) };
        assert_eq!(st, 0);
        Self(v)
    }
    fn p(&mut self) -> *mut c_void {
        self.0.as_mut_ptr().cast()
    }
    fn yaml(&mut self) -> String {
        let mut b = vec![core::ffi::c_char::default(); 8192];
        let mut n = 0;
        // SAFETY: valid pointers.
        let s = unsafe {
            rm_cosmo_settings_yaml(
                self.p(),
                b.as_mut_ptr(),
                b.len(),
                &raw mut n,
                ptr::null_mut(),
            )
        };
        assert_eq!(s, 0);
        // SAFETY: zero-terminated by the call.
        unsafe { CStr::from_ptr(b.as_ptr()) }
            .to_str()
            .expect("test input is valid")
            .to_owned()
    }
    fn get(&mut self, k: &str) -> f64 {
        let k = CString::new(k).expect("test input is valid");
        let mut o = 0.0;
        // SAFETY: the pointers are valid for the call.
        let st =
            unsafe { rm_cosmo_settings_get(self.p(), k.as_ptr(), &raw mut o, ptr::null_mut()) };
        assert_eq!(st, 0);
        o
    }
    fn yaml_apply(&mut self, t: &str, d: *mut RmCosmoErrorDetail) -> (i32, usize) {
        let t = CString::new(t).expect("test input is valid");
        let mut n = 99;
        // SAFETY: valid pointers.
        (
            unsafe { rm_cosmo_settings_apply_yaml(self.p(), t.as_ptr(), &raw mut n, d) },
            n,
        )
    }
}

fn rust_yaml(s: &Settings) -> String {
    s.yaml().to_string()
}

#[test]
fn default_matches_rust_and_fingerprint() {
    let mut b = Block::new();
    assert_eq!(b.yaml(), rust_yaml(&Settings::DEFAULT));
    let mut f = 0_u64;
    // SAFETY: the pointers are valid for the call.
    let st = unsafe { rm_cosmo_settings_fingerprint(b.p(), &raw mut f, ptr::null_mut()) };
    assert_eq!(st, 0);
    assert_eq!(f, Settings::DEFAULT.fingerprint());
    // SAFETY: the pointers are valid for the call.
    let st = unsafe { rm_cosmo_settings_validate(b.p(), ptr::null_mut()) };
    assert_eq!(st, 0);
}

#[test]
fn accepted_forms_and_errors_like_rust() {
    let t = "cosmo:\n  parameters: planck2018_ttteee_lowe_lensing_bao\n  parameters.h0: 70\n  parameters.h0_sd: 1.2\n  include_radiation: 0\n  halo_reference: 'mean'\n";
    let mut b = Block::new();
    assert_eq!(b.yaml_apply(t, ptr::null_mut()), (0, 5));
    let mut s = Settings::DEFAULT;
    s.apply_yaml(t).expect("test input is valid");
    assert_eq!(b.yaml(), rust_yaml(&s));
    assert_eq!(b.get("parameters.h0_sd"), 1.2);

    let bad = "cosmo:\n  halo_overdensti: 5\n";
    let e = Settings::DEFAULT.clone().apply_yaml(bad).unwrap_err();
    let mut b = Block::new();
    let before = b.yaml();
    let mut d = core::mem::MaybeUninit::<RmCosmoErrorDetail>::uninit();
    let (st, _) = b.yaml_apply(bad, d.as_mut_ptr());
    // SAFETY: written by the call.
    let d = unsafe { d.assume_init() };
    assert_eq!(st & 255, RM_COSMO_INVALID_INPUT);
    assert_eq!(
        (d.index, d.expected, d.found),
        (u64::from(e.line), u64::from(e.start), u64::from(e.end))
    );
    assert_eq!(b.yaml(), before, "a failed apply changes nothing");
}

#[test]
fn env_text_env_var_set_and_named() {
    let mut b = Block::new();
    let t = CString::new("RICEMATH_COSMO_W0=-0.9\nOTHER=1\n").expect("test input is valid");
    let mut n = 0_usize;
    // SAFETY: the pointers are valid for the call.
    let st =
        unsafe { rm_cosmo_settings_apply_env_text(b.p(), t.as_ptr(), &raw mut n, ptr::null_mut()) };
    assert_eq!(st, 0);
    assert_eq!(n, 1);
    assert_eq!(b.get("w0"), -0.9);
    let (nm, v) = (
        CString::new("RICEMATH_COSMO_HALO_OVERDENSITY").expect("test input is valid"),
        CString::new("500").expect("test input is valid"),
    );
    let mut u = 0;
    // SAFETY: valid pointers.
    assert_eq!(
        unsafe {
            rm_cosmo_settings_apply_env_var(b.p(), nm.as_ptr(), v.as_ptr(), &mut u, ptr::null_mut())
        },
        0
    );
    assert_eq!((u, b.get("halo_overdensity")), (1, 500.0));
    let other = CString::new("HOME").expect("test input is valid");
    // SAFETY: valid pointers.
    assert_eq!(
        unsafe {
            rm_cosmo_settings_apply_env_var(
                b.p(),
                other.as_ptr(),
                v.as_ptr(),
                &mut u,
                ptr::null_mut(),
            )
        },
        0
    );
    assert_eq!(u, 0);
    let k = CString::new("parameters.h0").expect("test input is valid");
    // SAFETY: the pointers are valid for the call.
    let st =
        unsafe { rm_cosmo_settings_set_with_sd(b.p(), k.as_ptr(), 68.0, 0.5, ptr::null_mut()) };
    assert_eq!(st, 0);
    assert_eq!(
        (b.get("parameters.h0"), b.get("parameters.h0_sd")),
        (68.0, 0.5)
    );
    // SAFETY: valid pointers.
    let s = unsafe { rm_cosmo_settings_set(b.p(), k.as_ptr(), -1.0, ptr::null_mut()) };
    assert_eq!(s & 255, RM_COSMO_INVALID_INPUT);
    assert_eq!(b.get("parameters.h0"), 68.0);
    let (k2, nm2) = (
        CString::new("parameters").expect("test input is valid"),
        CString::new("planck2018_ttteee_lowe_lensing_bao").expect("test input is valid"),
    );
    // SAFETY: the pointers are valid for the call.
    let st =
        unsafe { rm_cosmo_settings_set_named(b.p(), k2.as_ptr(), nm2.as_ptr(), ptr::null_mut()) };
    assert_eq!(st, 0);
}

#[test]
fn with_function_info_and_null() {
    let mut b = Block::new();
    let mut o = 0.0_f64;
    // SAFETY: the pointers are valid for the call.
    let st =
        unsafe { rm_cosmo_settings_comoving_distance(b.p(), 1.0, &raw mut o, ptr::null_mut()) };
    assert_eq!(st, 0);
    assert_eq!(
        o.to_bits(),
        comoving_distance_with(&Settings::DEFAULT, 1.0)
            .expect("test input is valid")
            .to_bits()
    );
    // SAFETY: valid pointers.
    let s =
        unsafe { rm_cosmo_settings_comoving_distance(b.p(), -1.0, &raw mut o, ptr::null_mut()) };
    assert_eq!(s & 255, RM_COSMO_INVALID_INPUT);
    let n = rm_cosmo_settings_info_count();
    assert_eq!(n, Settings::info().count());
    let mut i = core::mem::MaybeUninit::<RmCosmoKeyInfo>::uninit();
    // SAFETY: the pointers are valid for the call.
    let st = unsafe { rm_cosmo_settings_info(0, i.as_mut_ptr(), ptr::null_mut()) };
    assert_eq!(st, 0);
    // SAFETY: written by the call.
    let i = unsafe { i.assume_init() };
    // SAFETY: zero-terminated.
    assert_eq!(
        unsafe { CStr::from_ptr(i.key.as_ptr()) }
            .to_str()
            .expect("test input is valid"),
        Settings::info().next().expect("test input is valid").key
    );
    // SAFETY: null on purpose.
    let s =
        unsafe { rm_cosmo_settings_get(ptr::null_mut(), ptr::null(), &raw mut o, ptr::null_mut()) };
    assert_eq!(s & 255, RM_COSMO_NULL_POINTER);
    // SAFETY: valid pointers.
    let s = unsafe { rm_cosmo_settings_yaml(b.p(), ptr::null_mut(), 0, &mut 0, ptr::null_mut()) };
    assert_eq!(s & 255, RM_COSMO_INVALID_INPUT);
}
