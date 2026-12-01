//! Native fixture replay: dispatcher results must equal independent core calls.
use core::error::Error as StdError;
use ricemath_cosmo::{Error, Float};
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
fn direct<T: Float>(name: &str, values: &[f64; 9], extra: &[f64]) -> Result<Vec<f64>, Error> {
    let [kind, dark, h0, om0, ode0, t_cmb0, n_eff, w0, wa] = *values;
    let t = T::from_f64;
    let c = build(&RmCosmoParams {
        kind: i32::from(kind != 0.0),
        dark_energy: if dark == 0.0 {
            0
        } else if dark == 1.0 {
            1
        } else {
            2
        },
        h0: t(h0),
        om0: t(om0),
        ode0: t(ode0),
        t_cmb0: t(t_cmb0),
        n_eff: t(n_eff),
        w0: t(w0),
        wa: t(wa),
    })?;
    if name == "model" {
        let m = model_of(&c);
        let mut out = vec![m.h0, m.om0, m.ode0, m.ogamma0, m.onu0, m.or0, m.ok0]
            .into_iter()
            .map(Float::to_f64)
            .collect::<Vec<_>>();
        out.push(f64::from(m.flat));
        return Ok(out);
    }
    let z = t(extra.first().copied().unwrap_or(0.0));
    let z2 = t(extra.get(1).copied().unwrap_or(0.0));
    let value = match name {
        "age" => ricemath_cosmo::time::age(&c, z),
        "hubble_time" => Ok(ricemath_cosmo::time::hubble_time(&c)),
        "lookback_time" => ricemath_cosmo::time::lookback_time(&c, z),
        "angular_diameter_distance" => ricemath_cosmo::distance::angular_diameter_distance(&c, z),
        "comoving_distance" => ricemath_cosmo::distance::comoving_distance(&c, z),
        "luminosity_distance" => ricemath_cosmo::distance::luminosity_distance(&c, z),
        "angular_diameter_distance_between" => {
            ricemath_cosmo::transverse::angular_diameter_distance_between(&c, z, z2)
        }
        "comoving_distance_between" => {
            ricemath_cosmo::transverse::comoving_distance_between(&c, z, z2)
        }
        "hubble_distance" => Ok(ricemath_cosmo::transverse::hubble_distance(&c)),
        "transverse_comoving_distance" => {
            ricemath_cosmo::transverse::transverse_comoving_distance(&c, z)
        }
        "comoving_kpc_per_arcmin" => ricemath_cosmo::scale::comoving_kpc_per_arcmin(&c, z),
        "distance_modulus" => ricemath_cosmo::scale::distance_modulus(&c, z),
        "proper_kpc_per_arcmin" => ricemath_cosmo::scale::proper_kpc_per_arcmin(&c, z),
        "comoving_volume" => ricemath_cosmo::volume::comoving_volume(&c, z),
        "differential_comoving_volume" => {
            ricemath_cosmo::volume::differential_comoving_volume(&c, z)
        }
        "critical_density" => ricemath_cosmo::density::critical_density(&c, z),
        "dark_energy_density_scale" => ricemath_cosmo::density::dark_energy_density_scale(&c, z),
        "dark_energy_w" => ricemath_cosmo::density::dark_energy_w(&c, z),
        "omega_curvature" => ricemath_cosmo::density::omega_curvature(&c, z),
        "omega_dark_energy" => ricemath_cosmo::density::omega_dark_energy(&c, z),
        "omega_matter" => ricemath_cosmo::density::omega_matter(&c, z),
        "omega_neutrino" => ricemath_cosmo::density::omega_neutrino(&c, z),
        "omega_photon" => ricemath_cosmo::density::omega_photon(&c, z),
        "e_function" => ricemath_cosmo::hubble::e_function(&c, z),
        "hubble_parameter" => ricemath_cosmo::hubble::hubble_parameter(&c, z),
        "inv_e_function" => ricemath_cosmo::hubble::inv_e_function(&c, z),
        "redshift_at_age" => ricemath_cosmo::inverse_time::redshift_at_age(&c, z),
        "redshift_at_lookback_time" => {
            ricemath_cosmo::inverse_time::redshift_at_lookback_time(&c, z)
        }
        "redshift_at_comoving_distance" => {
            ricemath_cosmo::inverse::redshift_at_comoving_distance(&c, z)
        }
        "redshift_at_distance_modulus" => {
            ricemath_cosmo::inverse::redshift_at_distance_modulus(&c, z)
        }
        "redshift_at_luminosity_distance" => {
            ricemath_cosmo::inverse::redshift_at_luminosity_distance(&c, z)
        }
        _ => {
            return Err(Error::InvalidInput {
                name: "function",
                reason: "unknown direct function",
            });
        }
    }?;
    Ok(vec![value.to_f64()])
}
fn hex(values: &[f64]) -> String {
    values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}
fn replay<T: Float>(files: [(&str, &str); 3], expected: usize) -> Result<usize, Failure> {
    let precision = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    let mut models = BTreeMap::new();
    let mut count = 0;
    let mut failed = 0;
    let mut stdout = io::BufWriter::new(io::stdout().lock());
    for (file, text) in files {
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
            let mut extra = Vec::new();
            for key in if file.starts_with("inverse") {
                &["value"][..]
            } else if is_model {
                &[][..]
            } else {
                &["z", "z2"][..]
            } {
                let value = field(&row, key)?;
                if value != "-" {
                    extra.push(number(value)?);
                }
            }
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
                Err(Fault::Core(e)) => (
                    error_status(&e),
                    if let Error::InvalidInput { name, .. } = e {
                        name
                    } else {
                        "-"
                    },
                ),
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
    let a = replay::<f64>(
        [
            (
                "models.tsv",
                include_str!("../../tests/fixtures/models.tsv"),
            ),
            (
                "values.tsv",
                include_str!("../../tests/fixtures/values.tsv"),
            ),
            (
                "inverse.tsv",
                include_str!("../../tests/fixtures/inverse.tsv"),
            ),
        ],
        8731,
    )?;
    let b = replay::<f32>(
        [
            (
                "models_f32.tsv",
                include_str!("../../tests/fixtures/models_f32.tsv"),
            ),
            (
                "values_f32.tsv",
                include_str!("../../tests/fixtures/values_f32.tsv"),
            ),
            (
                "inverse_f32.tsv",
                include_str!("../../tests/fixtures/inverse_f32.tsv"),
            ),
        ],
        8721,
    )?;
    writeln!(io::stdout(), "END {}", a + b)?;
    Ok(())
}
