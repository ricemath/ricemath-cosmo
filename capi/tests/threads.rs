//! Four threads replay calls and compare self-contained codes and value bits.

use core::ptr;
use ricemath_cosmo_capi::{
    rm_cosmo_age as ricemath_cosmo_capi_age, rm_cosmo_age_f32 as ricemath_cosmo_capi_age_f32,
    rm_cosmo_distance_modulus as ricemath_cosmo_capi_modulus,
    rm_cosmo_distance_modulus_f32 as ricemath_cosmo_capi_modulus_f32,
    rm_cosmo_particle_horizon as ricemath_cosmo_capi_horizon,
    rm_cosmo_particle_horizon_f32 as ricemath_cosmo_capi_horizon_f32,
};
use std::collections::BTreeMap;

use ricemath_cosmo_capi::{
    RM_COSMO_DE_CONSTANT_W, RM_COSMO_DE_LAMBDA, RM_COSMO_DE_W0WA, RM_COSMO_INVALID_INPUT,
    RM_COSMO_KIND_CURVED, RM_COSMO_KIND_FLAT, RM_COSMO_NO_VALUE, RmCosmoErrorDetail, RmCosmoParams,
    rm_cosmo_age, rm_cosmo_comoving_distance_between, rm_cosmo_error_kind,
    rm_cosmo_error_kind_name, rm_cosmo_luminosity_distance,
    rm_cosmo_redshift_at_luminosity_distance,
};

type Checked<T> = Result<T, String>;

struct Sheet {
    columns: Vec<&'static str>,
    rows: Vec<Vec<&'static str>>,
}

impl Sheet {
    fn open(text: &'static str) -> Checked<Self> {
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns = lines
            .next()
            .ok_or_else(|| "fixture has no column names".to_string())?
            .split('\t')
            .collect();
        let rows = lines.map(|l| l.split('\t').collect()).collect();
        Ok(Self { columns, rows })
    }

    fn get<'a>(&'a self, row: &'a [&'static str], column: &str) -> Checked<&'a str> {
        let index = self
            .columns
            .iter()
            .position(|c| *c == column)
            .ok_or_else(|| format!("no column {column}"))?;
        row.get(index)
            .copied()
            .ok_or_else(|| format!("short row at {column}"))
    }
}

fn num(s: &str) -> Checked<f64> {
    if s == "-" {
        Ok(0.0)
    } else {
        s.parse().map_err(|e| format!("fixture number {s}: {e}"))
    }
}

fn params(sheet: &Sheet, row: &[&'static str]) -> Checked<RmCosmoParams<f64>> {
    let kind = match sheet.get(row, "kind")? {
        "flat" => RM_COSMO_KIND_FLAT,
        "curved" => RM_COSMO_KIND_CURVED,
        other => return Err(format!("unknown kind {other}")),
    };
    let dark_energy = match sheet.get(row, "de")? {
        "lambda" => RM_COSMO_DE_LAMBDA,
        "w" => RM_COSMO_DE_CONSTANT_W,
        "w0wa" => RM_COSMO_DE_W0WA,
        other => return Err(format!("unknown dark energy {other}")),
    };
    Ok(RmCosmoParams {
        h0: num(sheet.get(row, "h0")?)?,
        om0: num(sheet.get(row, "om0")?)?,
        ode0: num(sheet.get(row, "ode0")?)?,
        t_cmb0: num(sheet.get(row, "t_cmb0")?)?,
        n_eff: num(sheet.get(row, "n_eff")?)?,
        w0: num(sheet.get(row, "w0")?)?,
        wa: num(sheet.get(row, "wa")?)?,
        kind,
        dark_energy,
    })
}

#[derive(Clone, Copy)]
enum Kind {
    Luminosity,
    Age,
    RedshiftAtLuminosity,
}

#[derive(Clone, Copy)]
struct Job {
    kind: Kind,
    params: RmCosmoParams<f64>,
    value: f64,
}

#[derive(Clone, Copy, PartialEq)]
struct Seen {
    status: i32,
    bits: u64,
    detail: RmCosmoErrorDetail,
}

fn once(job: &Job) -> Seen {
    let mut out = -12345.5_f64;
    let mut detail = empty_detail();
    let status = match job.kind {
        Kind::Luminosity => {
            // SAFETY: params, out and detail refer to live, disjoint local values.
            unsafe {
                rm_cosmo_luminosity_distance(
                    &raw const job.params,
                    job.value,
                    &raw mut out,
                    &raw mut detail,
                )
            }
        }
        Kind::Age => {
            // SAFETY: params, out and detail refer to live, disjoint local values.
            unsafe {
                rm_cosmo_age(
                    &raw const job.params,
                    job.value,
                    &raw mut out,
                    &raw mut detail,
                )
            }
        }
        Kind::RedshiftAtLuminosity => {
            // SAFETY: params, out and detail refer to live, disjoint local values.
            unsafe {
                rm_cosmo_redshift_at_luminosity_distance(
                    &raw const job.params,
                    job.value,
                    &raw mut out,
                    &raw mut detail,
                )
            }
        }
    };
    Seen {
        status,
        bits: out.to_bits(),
        detail,
    }
}

fn push_rows(
    jobs: &mut Vec<Job>,
    sheet: &Sheet,
    models: &BTreeMap<&str, RmCosmoParams<f64>>,
    function: &str,
    kind: Kind,
    argument: &str,
) -> Checked<usize> {
    let mut errors = 0_usize;
    for row in &sheet.rows {
        if sheet.get(row, "function")? != function {
            continue;
        }
        let id = sheet.get(row, "model")?;
        let built = models
            .get(id)
            .ok_or_else(|| format!("unknown model {id}"))?;
        jobs.push(Job {
            kind,
            params: *built,
            value: num(sheet.get(row, argument)?)?,
        });
        let missing = if argument == "z" {
            sheet.get(row, "o")? == "-"
        } else {
            sheet.get(row, "z")? == "-"
        };
        errors += usize::from(missing);
    }
    Ok(errors)
}

fn jobs() -> Checked<Vec<Job>> {
    let models = Sheet::open(include_str!("../../tests/fixtures/models.tsv"))?;
    let values = Sheet::open(include_str!("../../tests/fixtures/values.tsv"))?;
    let inverse = Sheet::open(include_str!("../../tests/fixtures/inverse.tsv"))?;
    let mut by_id = BTreeMap::new();
    let mut bad = None;
    for row in &models.rows {
        let built = params(&models, row)?;
        if models.get(row, "error")? == "-" {
            let id = models.get(row, "id")?;
            if by_id.insert(id, built).is_some() {
                return Err(format!("duplicate model {id}"));
            }
        } else if bad.is_none() {
            bad = Some(built);
        }
    }
    let mut out = Vec::new();
    let age_errors = push_rows(&mut out, &values, &by_id, "age", Kind::Age, "z")?;
    push_rows(
        &mut out,
        &values,
        &by_id,
        "luminosity_distance",
        Kind::Luminosity,
        "z",
    )?;
    push_rows(
        &mut out,
        &inverse,
        &by_id,
        "redshift_at_luminosity_distance",
        Kind::RedshiftAtLuminosity,
        "value",
    )?;
    if age_errors == 0 {
        return Err("no age NoValue row".to_string());
    }
    let Some(bad) = bad else {
        return Err("models.tsv has no invalid model".to_string());
    };
    out.push(Job {
        kind: Kind::Age,
        params: bad,
        value: 1.0,
    });
    Ok(out)
}

fn rounds(jobs: &[Job], expected: &[Seen], start: usize) -> Result<(), String> {
    let n = jobs.len();
    for _round in 0..3 {
        for step in 0..n {
            let i = (start + step) % n;
            let Some(job) = jobs.get(i) else {
                return Err(format!("missing row {i}"));
            };
            let Some(want) = expected.get(i) else {
                return Err(format!("missing expected row {i}"));
            };
            let got = once(job);
            if got != *want {
                return Err(format!(
                    "row {i} from start {start}: status {} vs {}, bits {} vs {}",
                    got.status, want.status, got.bits, want.bits,
                ));
            }
        }
    }
    Ok(())
}

#[test]
fn codes_and_bits_on_each_thread() -> Result<(), String> {
    let jobs = jobs()?;
    let expected: Vec<Seen> = jobs.iter().map(once).collect();
    assert!(expected.iter().any(|s| s.status == RM_COSMO_NO_VALUE));
    assert!(
        expected
            .iter()
            .any(|s| rm_cosmo_error_kind(s.status) == RM_COSMO_INVALID_INPUT)
    );
    let n = jobs.len();
    assert!(n >= 4, "need four different start rows");
    let jobs_ref = &jobs;
    let expected_ref = &expected;
    let mut failures = Vec::new();
    std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for thread in 0..4 {
            let start = thread * n / 4;
            handles.push(scope.spawn(move || rounds(jobs_ref, expected_ref, start)));
        }
        for handle in handles {
            match handle.join() {
                Ok(Ok(())) => {}
                Ok(Err(message)) => failures.push(message),
                Err(_) => failures.push("a thread panicked".to_string()),
            }
        }
    });
    if failures.is_empty() {
        Ok(())
    } else {
        Err(format!("thread results differed:\n{}", failures.join("\n")))
    }
}

#[test]
fn code_decodes_after_origin_thread_ends() -> Result<(), String> {
    let code = std::thread::spawn(|| {
        let mut out = -1.0;
        // SAFETY: a null params pointer is supported and out is live.
        unsafe { rm_cosmo_age(ptr::null(), 0.0, &raw mut out, ptr::null_mut()) }
    })
    .join()
    .map_err(|_| "thread panicked".to_string())?;
    std::thread::spawn(move || {
        let p = RmCosmoParams {
            h0: 70.0,
            om0: 0.3,
            ode0: 0.0,
            t_cmb0: 0.0,
            n_eff: 0.0,
            w0: 0.0,
            wa: 0.0,
            kind: 0,
            dark_energy: 0,
        };
        assert_eq!(
            // SAFETY: params is live and a null output pointer is supported.
            unsafe { rm_cosmo_age(&raw const p, 0.0, ptr::null_mut(), ptr::null_mut(),) },
            772
        );
        assert_eq!(rm_cosmo_error_kind(code), 4);
        // SAFETY: the decoder returns a static nul-terminated string.
        let name = unsafe { core::ffi::CStr::from_ptr(rm_cosmo_error_kind_name(code)) };
        assert_eq!(name, c"null_pointer");
        assert_eq!((code >> 8) - 1, 0);
    })
    .join()
    .map_err(|_| "thread panicked".to_string())?;
    Ok(())
}

fn empty_detail() -> RmCosmoErrorDetail {
    RmCosmoErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}

#[test]
fn concurrent_failures_keep_their_own_details() {
    let barrier = std::sync::Barrier::new(4);
    std::thread::scope(|scope| {
        for (case, code, field) in [
            (0, 257, "h0"),
            (1, 257, "kind"),
            (2, 513, "z"),
            (3, 769, "z2"),
        ] {
            let barrier = &barrier;
            scope.spawn(move || {
                let mut p = RmCosmoParams {
                    h0: 70.0,
                    om0: 0.3,
                    ode0: 0.0,
                    t_cmb0: 0.0,
                    n_eff: 0.0,
                    w0: 0.0,
                    wa: 0.0,
                    kind: 0,
                    dark_energy: 0,
                };
                if case == 0 {
                    p.h0 = -70.0;
                }
                if case == 1 {
                    p.kind = 9;
                }
                let mut out = -123.0;
                let mut detail = empty_detail();
                barrier.wait();
                let status = if case == 3 {
                    // SAFETY: params, out and detail are live and disjoint.
                    unsafe {
                        rm_cosmo_comoving_distance_between(
                            &raw const p,
                            2.0,
                            1.0,
                            &raw mut out,
                            &raw mut detail,
                        )
                    }
                } else {
                    let z = if case == 2 { -1.0 } else { 1.0 };
                    // SAFETY: params, out and detail are live and disjoint.
                    unsafe { rm_cosmo_age(&raw const p, z, &raw mut out, &raw mut detail) }
                };
                assert_eq!((status, detail.code), (code, code));
                let mut expected = [0; 32];
                for (dst, byte) in expected.iter_mut().zip(field.bytes()) {
                    *dst = core::ffi::c_char::from_ne_bytes([byte]);
                }
                assert_eq!(detail.field, expected);
            });
        }
    });
}

macro_rules! public_isolation {
    ($test:ident, $t:ty, $age:ident, $modulus:ident, $horizon:ident) => {
        #[test]
        fn $test() -> Checked<()> {
            // Given simultaneous ordinary failures, when every thread then succeeds,
            // complete per-call details and failed outputs remain independent.
            let barrier = std::sync::Barrier::new(4);
            std::thread::scope(|scope| {
                let mut handles = Vec::new();
                for case in 0..4 {
                    let barrier = &barrier;
                    handles.push(scope.spawn(move || -> Checked<()> {
                        let base = RmCosmoParams {
                            h0: 70.0,
                            om0: 0.3,
                            ode0: 0.0,
                            t_cmb0: 0.0,
                            n_eff: 0.0,
                            w0: 0.0,
                            wa: 0.0,
                            kind: 0,
                            dark_energy: 0,
                        };
                        let difficult = RmCosmoParams {
                            kind: 1,
                            om0: 1e-40,
                            ode0: 0.7,
                            ..base
                        };
                        let (p, z, call): (_, _, super_call!($t)) = match case {
                            0 => (base, -1.0, $age),
                            1 => (base, 0.0, $modulus),
                            2 => (difficult, 0.0, $horizon),
                            _ => (base, 1.0, $age),
                        };
                        let model = ricemath_cosmo_capi::build(&p).map_err(|e| e.to_string())?;
                        let core = match case {
                            1 => ricemath_cosmo::distance_modulus(&model, z),
                            2 => ricemath_cosmo::transverse::particle_horizon(&model, z),
                            _ => ricemath_cosmo::age(&model, z),
                        };
                        let expected = core.as_ref().err().map_or_else(empty_detail, |error| {
                            ricemath_cosmo_capi::fault_of(error, &["params", "z", "out"]).detail()
                        });
                        let marker: $t = -12345.5;
                        let mut out = marker;
                        let mut detail = empty_detail();
                        // SAFETY: params, out and detail are live, typed, disjoint locals.
                        let status = unsafe { call(&p, z, &raw mut out, &raw mut detail) };
                        barrier.wait();
                        assert_eq!(detail, expected);
                        assert_eq!(status, expected.code);
                        assert_eq!(
                            rm_cosmo_error_kind(status),
                            match case {
                                0 => 1,
                                1 => 2,
                                2 => 3,
                                _ => 0,
                            }
                        );
                        match core {
                            Ok(value) => assert_eq!(out.to_bits(), value.to_bits()),
                            Err(_) => assert_eq!(out.to_bits(), marker.to_bits()),
                        }
                        let saved = detail;
                        // Reuse a dirty detail so a success must clear every field.
                        // SAFETY: params, out and detail are live, typed, disjoint locals.
                        let status = unsafe { $age(&base, 1.0, &raw mut out, &raw mut detail) };
                        barrier.wait();
                        assert_eq!(status, 0);
                        assert_eq!(detail, empty_detail());
                        assert_eq!(saved, expected);
                        let model = ricemath_cosmo_capi::build(&base).map_err(|e| e.to_string())?;
                        assert_eq!(
                            out.to_bits(),
                            ricemath_cosmo::age(&model, 1.0)
                                .map_err(|e| e.to_string())?
                                .to_bits()
                        );
                        Ok(())
                    }));
                }
                for handle in handles {
                    handle.join().map_err(|_| "thread panicked".to_string())??;
                }
                Ok(())
            })
        }
    };
}
macro_rules! super_call {
    ($t:ty) => { unsafe extern "C" fn(*const RmCosmoParams<$t>, $t, *mut $t, *mut RmCosmoErrorDetail) -> i32 };
}
public_isolation!(
    public_failure_isolation_f64,
    f64,
    ricemath_cosmo_capi_age,
    ricemath_cosmo_capi_modulus,
    ricemath_cosmo_capi_horizon
);
public_isolation!(
    public_failure_isolation_f32,
    f32,
    ricemath_cosmo_capi_age_f32,
    ricemath_cosmo_capi_modulus_f32,
    ricemath_cosmo_capi_horizon_f32
);
