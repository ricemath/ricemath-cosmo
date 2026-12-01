//! Four threads replay the same calls and each keeps its own error record.

use std::collections::BTreeMap;

use ricemath_cosmo_capi::{
    RM_COSMO_DE_CONSTANT_W, RM_COSMO_DE_LAMBDA, RM_COSMO_DE_W0WA, RM_COSMO_INVALID_INPUT,
    RM_COSMO_KIND_CURVED, RM_COSMO_KIND_FLAT, RM_COSMO_NO_VALUE, RM_COSMO_OK, RmCosmoError,
    RmCosmoParams, rm_cosmo_age, rm_cosmo_last_error, rm_cosmo_luminosity_distance,
    rm_cosmo_redshift_at_luminosity_distance,
};

struct Sheet {
    columns: Vec<&'static str>,
    rows: Vec<Vec<&'static str>>,
}

impl Sheet {
    fn open(text: &'static str) -> Self {
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns = lines.next().unwrap().split('\t').collect();
        let rows = lines.map(|l| l.split('\t').collect()).collect();
        Self { columns, rows }
    }

    fn get<'a>(&'a self, row: &'a [&'static str], column: &str) -> &'a str {
        row[self.columns.iter().position(|c| *c == column).unwrap()]
    }
}

fn num(s: &str) -> f64 {
    if s == "-" { 0.0 } else { s.parse().unwrap() }
}

fn params(sheet: &Sheet, row: &[&'static str]) -> RmCosmoParams<f64> {
    let n = |key: &str| num(sheet.get(row, key));
    let kind = match sheet.get(row, "kind") {
        "flat" => RM_COSMO_KIND_FLAT,
        "curved" => RM_COSMO_KIND_CURVED,
        other => panic!("unknown kind {other}"),
    };
    let dark_energy = match sheet.get(row, "de") {
        "lambda" => RM_COSMO_DE_LAMBDA,
        "w" => RM_COSMO_DE_CONSTANT_W,
        "w0wa" => RM_COSMO_DE_W0WA,
        other => panic!("unknown dark energy {other}"),
    };
    RmCosmoParams {
        h0: n("h0"),
        om0: n("om0"),
        ode0: n("ode0"),
        t_cmb0: n("t_cmb0"),
        n_eff: n("n_eff"),
        w0: n("w0"),
        wa: n("wa"),
        kind,
        dark_energy,
    }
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
    record: RmCosmoError,
}

fn record() -> RmCosmoError {
    let mut out = RmCosmoError {
        status: -99,
        name: [0; 28],
        reason: [0; 96],
    };
    // SAFETY: out points to a live local record.
    let status = unsafe { rm_cosmo_last_error(&mut out) };
    assert_eq!(status, RM_COSMO_OK);
    out
}

fn once(job: &Job) -> Seen {
    let mut out = -12345.5_f64;
    let status = match job.kind {
        Kind::Luminosity => {
            // SAFETY: params and out refer to live local values.
            unsafe { rm_cosmo_luminosity_distance(&job.params, job.value, &mut out) }
        }
        Kind::Age => {
            // SAFETY: params and out refer to live local values.
            unsafe { rm_cosmo_age(&job.params, job.value, &mut out) }
        }
        Kind::RedshiftAtLuminosity => {
            // SAFETY: params and out refer to live local values.
            unsafe { rm_cosmo_redshift_at_luminosity_distance(&job.params, job.value, &mut out) }
        }
    };
    Seen {
        status,
        bits: out.to_bits(),
        record: record(),
    }
}

fn push_rows(
    jobs: &mut Vec<Job>,
    sheet: &Sheet,
    models: &BTreeMap<&str, RmCosmoParams<f64>>,
    function: &str,
    kind: Kind,
    argument: &str,
) -> usize {
    let mut errors = 0_usize;
    for row in &sheet.rows {
        if sheet.get(row, "function") != function {
            continue;
        }
        let id = sheet.get(row, "model");
        let value = num(sheet.get(row, argument));
        jobs.push(Job {
            kind,
            params: models[id],
            value,
        });
        if argument == "z" && sheet.get(row, "o") == "-" {
            errors += 1;
        }
        if argument == "value" && sheet.get(row, "z") == "-" {
            errors += 1;
        }
    }
    errors
}

fn jobs() -> Vec<Job> {
    let models = Sheet::open(include_str!("../../tests/fixtures/models.tsv"));
    let values = Sheet::open(include_str!("../../tests/fixtures/values.tsv"));
    let inverse = Sheet::open(include_str!("../../tests/fixtures/inverse.tsv"));
    let mut by_id = BTreeMap::new();
    let mut bad = None;
    for row in &models.rows {
        let built = params(&models, row);
        if models.get(row, "error") == "-" {
            assert!(by_id.insert(models.get(row, "id"), built).is_none());
        } else if bad.is_none() {
            bad = Some(built);
        }
    }
    let mut jobs = Vec::new();
    let age_errors = push_rows(&mut jobs, &values, &by_id, "age", Kind::Age, "z");
    push_rows(
        &mut jobs,
        &values,
        &by_id,
        "luminosity_distance",
        Kind::Luminosity,
        "z",
    );
    push_rows(
        &mut jobs,
        &inverse,
        &by_id,
        "redshift_at_luminosity_distance",
        Kind::RedshiftAtLuminosity,
        "value",
    );
    assert!(age_errors > 0, "no age NoValue row");
    jobs.push(Job {
        kind: Kind::Age,
        params: bad.expect("models.tsv has an invalid model"),
        value: 1.0,
    });
    jobs
}

fn rounds(jobs: &[Job], expected: &[Seen], start: usize) -> Result<(), String> {
    let n = jobs.len();
    for _round in 0..3 {
        for step in 0..n {
            let i = (start + step) % n;
            let got = once(&jobs[i]);
            if got != expected[i] {
                return Err(format!(
                    "row {i} from start {start}: status {} vs {}, bits {} vs {}",
                    got.status, expected[i].status, got.bits, expected[i].bits
                ));
            }
        }
    }
    Ok(())
}

#[test]
fn error_record_of_each_thread() {
    let jobs = jobs();
    let expected: Vec<Seen> = jobs.iter().map(once).collect();
    assert!(expected.iter().any(|s| s.status == RM_COSMO_NO_VALUE));
    assert!(expected.iter().any(|s| s.status == RM_COSMO_INVALID_INPUT));
    let n = jobs.len();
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
            if let Err(message) = handle.join().unwrap() {
                failures.push(message);
            }
        }
    });
    assert!(
        failures.is_empty(),
        "thread record differed:\n{}",
        failures.join("\n")
    );
}
