//! Four threads replay calls and compare self-contained codes and value bits.

use std::collections::BTreeMap;

use ricemath_cosmo_capi::{
    RM_COSMO_DE_CONSTANT_W, RM_COSMO_DE_LAMBDA, RM_COSMO_DE_W0WA, RM_COSMO_INVALID_INPUT,
    RM_COSMO_KIND_CURVED, RM_COSMO_KIND_FLAT, RM_COSMO_NO_VALUE, RmCosmoParams, rm_cosmo_age,
    rm_cosmo_error_kind, rm_cosmo_error_kind_name, rm_cosmo_luminosity_distance,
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
}

fn once(job: &Job) -> Seen {
    let mut out = -12345.5_f64;
    let status = match job.kind {
        Kind::Luminosity => {
            // SAFETY: params and out refer to live local values.
            unsafe {
                rm_cosmo_luminosity_distance(
                    &raw const job.params,
                    job.value,
                    &raw mut out,
                    core::ptr::null_mut(),
                )
            }
        }
        Kind::Age => {
            // SAFETY: params and out refer to live local values.
            unsafe {
                rm_cosmo_age(
                    &raw const job.params,
                    job.value,
                    &raw mut out,
                    core::ptr::null_mut(),
                )
            }
        }
        Kind::RedshiftAtLuminosity => {
            // SAFETY: params and out refer to live local values.
            unsafe {
                rm_cosmo_redshift_at_luminosity_distance(
                    &raw const job.params,
                    job.value,
                    &raw mut out,
                    core::ptr::null_mut(),
                )
            }
        }
    };
    Seen {
        status,
        bits: out.to_bits(),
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
        unsafe { rm_cosmo_age(core::ptr::null(), 0.0, &raw mut out, core::ptr::null_mut()) }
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
            unsafe {
                rm_cosmo_age(
                    &raw const p,
                    0.0,
                    core::ptr::null_mut(),
                    core::ptr::null_mut(),
                )
            },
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
