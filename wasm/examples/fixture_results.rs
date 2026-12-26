//! Native fixture replay: dispatcher results must equal independent core calls.
use core::error::Error as StdError;
use ricemath_cosmo::{
    Cosmology, Error, Float, density, distance, hubble, inverse, inverse_time, scale, time,
    transverse, volume,
};
use ricemath_cosmo_capi::{RmCosmoParams, build, error_status, model_of};
use ricemath_cosmo_wasm::{FUNCTION_NAMES, Fault, call};
use std::collections::BTreeMap;
use std::io::{self, Write};
type Failure = Box<dyn StdError>;
type Row<'a> = BTreeMap<&'a str, &'a str>;
fn field<'a>(row: &Row<'a>, name: &str) -> Result<&'a str, Failure> {
    row.get(name)
        .copied()
        .ok_or_else(|| format!("missing column {name}").into())
}
fn number(text: &str) -> Result<f64, Failure> {
    Ok(if text == "-" {
        0.0
    } else {
        text.parse::<f64>()?
    })
}
fn rows(text: &str) -> Result<Vec<(usize, Row<'_>)>, Failure> {
    let mut lines = text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.starts_with('#'));
    let (_, header) = lines.next().ok_or("missing header")?;
    let columns: Vec<_> = header.split('\t').collect();
    lines
        .map(|(i, line)| {
            let values: Vec<_> = line.split('\t').collect();
            if values.len() != columns.len() {
                return Err("column count mismatch".into());
            }
            Ok((i + 1, columns.iter().copied().zip(values).collect()))
        })
        .collect()
}
fn model(row: &Row<'_>) -> Result<[f64; 9], Failure> {
    let kind = match field(row, "kind")? {
        "flat" => 0.0,
        "curved" => 1.0,
        _ => return Err("bad kind".into()),
    };
    let dark = match field(row, "de")? {
        "lambda" => 0.0,
        "w" => 1.0,
        "w0wa" => 2.0,
        _ => return Err("bad de".into()),
    };
    let n = |key| number(field(row, key)?);
    Ok([
        kind,
        dark,
        n("h0")?,
        n("om0")?,
        n("ode0")?,
        n("t_cmb0")?,
        n("n_eff")?,
        n("w0")?,
        n("wa")?,
    ])
}
fn core_model<T: Float>(values: &[f64; 9]) -> Result<Cosmology<T>, Error> {
    let [kind, dark, h0, om0, ode0, t_cmb0, n_eff, w0, wa] = *values;
    let t = T::from_f64;
    build(&RmCosmoParams {
        kind: i32::from(kind != 0.0),
        dark_energy: i32::from(dark > 0.0) + i32::from(dark > 1.0),
        h0: t(h0),
        om0: t(om0),
        ode0: t(ode0),
        t_cmb0: t(t_cmb0),
        n_eff: t(n_eff),
        w0: t(w0),
        wa: t(wa),
    })
}
fn direct<T: Float>(name: &str, values: &[f64; 9], extra: &[f64]) -> Result<Vec<f64>, Error> {
    let c = core_model::<T>(values)?;
    let t = T::from_f64;
    if name == "model" {
        let m = model_of(&c);
        let mut out = [m.h0, m.om0, m.ode0, m.ogamma0, m.onu0, m.or0, m.ok0]
            .map(Float::to_f64)
            .to_vec();
        out.push(f64::from(m.flat));
        return Ok(out);
    }
    let z = t(extra.first().copied().unwrap_or(0.0));
    let z2 = t(extra.get(1).copied().unwrap_or(0.0));
    // Each branch calls the core module directly; no dispatcher or oracle values are reused.
    macro_rules! unary {
        ($module:ident: $($function:ident),+) => { $(
            if name == stringify!($function) {
                return $module::$function(&c, z).map(|v| vec![v.to_f64()]);
            }
        )+ };
    }
    unary!(time: age, lookback_time);
    unary!(distance: angular_diameter_distance, comoving_distance, luminosity_distance);
    unary!(transverse: transverse_comoving_distance, particle_horizon);
    unary!(scale: comoving_kpc_per_arcmin, distance_modulus, proper_kpc_per_arcmin);
    unary!(volume: comoving_volume, differential_comoving_volume);
    unary!(density: growth_factor, growth_rate);
    unary!(density: critical_density, dark_energy_density_scale, dark_energy_w,
        omega_curvature, omega_dark_energy, omega_matter, omega_neutrino, omega_photon);
    unary!(hubble: e_function, hubble_parameter, inv_e_function);
    unary!(inverse_time: redshift_at_age, redshift_at_lookback_time);
    unary!(inverse: redshift_at_comoving_distance, redshift_at_distance_modulus, redshift_at_luminosity_distance);
    let value = match name {
        "hubble_time" => time::hubble_time(&c),
        "hubble_distance" => transverse::hubble_distance(&c),
        "angular_diameter_distance_between" => {
            transverse::angular_diameter_distance_between(&c, z, z2)?
        }
        "comoving_distance_between" => transverse::comoving_distance_between(&c, z, z2)?,
        "sound_horizon" => transverse::sound_horizon(&c, z, z2)?,
        "comoving_volume_between" => volume::comoving_volume_between(&c, z, z2)?,
        _ => {
            return Err(Error::InvalidInput {
                name: "function",
                reason: "unknown direct function",
            });
        }
    };
    Ok(vec![value.to_f64()])
}
fn hex(values: &[f64]) -> String {
    values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}
fn extra_args(file: &str, row: &Row<'_>) -> Result<Vec<f64>, Failure> {
    let keys: &[&str] = if file.starts_with("models") {
        &[]
    } else if file.starts_with("sound_horizon") {
        &["ob0", "z"]
    } else if file.starts_with("volume_between") {
        &["z1", "z2"]
    } else if file.starts_with("growth") || file.starts_with("horizon") {
        &["z"]
    } else if file.starts_with("inverse") {
        &["value"]
    } else {
        &["z", "z2"]
    };
    keys.iter()
        .map(|key| field(row, key))
        .filter(|v| !matches!(v, Ok("-")))
        .map(|v| number(v?))
        .collect()
}
fn replay<T: Float, const N: usize>(
    files: [(&str, &str); N],
    expected: usize,
) -> Result<usize, Failure> {
    let precision = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    let mut models = BTreeMap::new();
    let mut count = 0;
    let mut failed = 0;
    let mut stdout = io::BufWriter::new(io::stdout().lock());
    for (path, text) in files {
        let file = path.rsplit('/').next().ok_or("missing filename")?;
        for (line, row) in rows(text)? {
            let is_model = file.starts_with("models");
            let name = if is_model {
                "model"
            } else {
                field(&row, "function")?
            };
            let values = if is_model {
                model(&row)?
            } else {
                *models.get(field(&row, "model")?).ok_or("unknown model")?
            };
            if is_model {
                models.insert(field(&row, "id")?, values);
            }
            let extra = extra_args(file, &row)?;
            let function = FUNCTION_NAMES
                .iter()
                .position(|n| n.to_bytes() == name.as_bytes())
                .ok_or("unknown function")?;
            let args: Vec<_> = values.into_iter().chain(extra.iter().copied()).collect();
            let mut out = Vec::new();
            let got = call::<T>(u32::try_from(function)?, &args, &mut out);
            let reference = direct::<T>(name, &values, &extra);
            let same = match (&got, &reference) {
                (Ok(()), Ok(want)) => hex(&out) == hex(want),
                (Err(Fault::Core(a)), Err(b)) => a == b && out.is_empty(),
                _ => false,
            };
            if !same {
                failed += 1;
                writeln!(
                    io::stderr(),
                    "{precision} {name} {file}:{line}: dispatcher {got:?} {out:?}, core {reference:?}"
                )?;
            }
            let (status, input) = match got {
                Ok(()) => (0, "-"),
                Err(Fault::Core(e @ Error::InvalidInput { name, .. })) => (error_status(&e), name),
                Err(Fault::Core(e)) => (error_status(&e), "-"),
                Err(Fault::BadCall(_)) => (100, "-"),
            };
            let results = if status == 0 { hex(&out) } else { "-".into() };
            writeln!(
                stdout,
                "R\t{precision}\t{name}\t{file}:{line}\t{}\t{status}\t{results}\t{input}",
                hex(&args)
            )?;
            count += 1;
        }
    }
    if failed != 0 || count != expected {
        return Err(format!(
            "{precision}: {failed} failed rows, {count} rows (expected {expected})"
        )
        .into());
    }
    Ok(count)
}
fn main() -> Result<(), Failure> {
    macro_rules! fixtures {
        ($($name:literal),+) => { [$(($name, include_str!(concat!("../../tests/fixtures/", $name)))),+] };
    }
    if std::env::args().any(|arg| arg == "--excel") {
        let a = replay::<f64, _>(
            fixtures!(
                "models.tsv",
                "../data/growth.tsv",
                "../data/horizon.tsv",
                "../data/sound_horizon.tsv",
                "../data/volume_between.tsv"
            ),
            273,
        )?;
        let b = replay::<f32, _>(
            fixtures!(
                "models_f32.tsv",
                "../data/growth_f32.tsv",
                "../data/horizon_f32.tsv",
                "../data/sound_horizon_f32.tsv",
                "../data/volume_between_f32.tsv"
            ),
            273,
        )?;
        writeln!(io::stdout(), "END {}", a + b)?;
        return Ok(());
    }
    if std::env::args().any(|arg| arg == "--growth") {
        let a = replay::<f64, _>(fixtures!("models.tsv", "../data/growth.tsv"), 120)?;
        let b = replay::<f32, _>(fixtures!("models_f32.tsv", "../data/growth_f32.tsv"), 120)?;
        writeln!(io::stdout(), "END {}", a + b)?;
        return Ok(());
    }
    let a = replay::<f64, _>(fixtures!("models.tsv", "values.tsv", "inverse.tsv"), 8731)?;
    let b = replay::<f32, _>(
        fixtures!("models_f32.tsv", "values_f32.tsv", "inverse_f32.tsv"),
        8721,
    )?;
    writeln!(io::stdout(), "END {}", a + b)?;
    Ok(())
}
