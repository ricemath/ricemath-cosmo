//! Executable README examples and checks for the documented public function index.
//!
//! Each example block of README.md is a tested copy: the macro `example!` holds the same code,
//! runs it, captures what `println!` writes and gives the code text and the output.
//! `readme_examples_run_and_print_the_shown_result` compares both with the README.

thread_local! {
    static CAPTURE: core::cell::RefCell<String> = const { core::cell::RefCell::new(String::new()) };
}

/// Write to the capture buffer of this thread. It replaces `println!` in this file.
macro_rules! println {
    ($($arg:tt)*) => {{
        let line = format!($($arg)*);
        CAPTURE.with(|buffer| {
            let mut buffer = buffer.borrow_mut();
            buffer.push_str(&line);
            buffer.push('\n');
        });
    }};
}

/// Run the code of one README example, as text and as a run.
/// Give the code as text and the captured output.
macro_rules! example {
    ({ $($body:tt)* }) => {{
        CAPTURE.with(|buffer| buffer.borrow_mut().clear());
        let run = || -> Result<(), Box<dyn core::error::Error>> {
            $($body)*
            Ok(())
        };
        run().unwrap();
        (stringify!($($body)*), CAPTURE.with(|buffer| buffer.borrow().clone()))
    }};
}

/// The tested copies of the README examples, in the order of README.md.
fn tested_examples() -> Vec<(&'static str, String)> {
    let mut all = Vec::new();
    all.extend(group_0());
    all.extend(group_1());
    all.extend(group_2());
    all.extend(group_3());
    all.extend(group_4());
    all.extend(group_5());
    all.extend(group_6a());
    all.extend(group_6());
    all.extend(group_7());
    all.extend(group_8());
    all.extend(group_9());
    all
}

/// Tested copies, part 0.
fn group_0() -> Vec<(&'static str, String)> {
    vec![
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, luminosity_distance};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            let distance_mpc = luminosity_distance(&model, 1.0)?;
            println!("{distance_mpc:.1} Mpc");
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Error, Radiation};
            let result = Cosmology::flat(-70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE);
            match result {
                Ok(_) => println!("model made"),
                Err(Error::InvalidInput { name, reason }) => {
                    println!("bad input {name}: {reason}");
                }
                Err(other) => println!("other error: {other}"),
            }
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.5} {:.5}", model.om0(), model.ode0());
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
            let model = Cosmology::new(
                70.0_f64,
                0.3,
                0.6,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.5} {}", model.ok0(), model.is_flat());
        }),
    ]
}

/// Tested copies, part 1.
fn group_1() -> Vec<(&'static str, String)> {
    vec![
        example!({
            use ricemath_cosmo::Radiation;
            let radiation = Radiation::new(2.725_f64, 3.046);
            println!("{} {}", radiation.t_cmb0, radiation.n_eff);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, e_function};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.5}", e_function(&model, 1.0)?);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, inv_e_function};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.5}", inv_e_function(&model, 1.0)?);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, hubble_parameter};
            let model = Cosmology::flat(
                70.0_f32,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.2}", hubble_parameter(&model, 1.0)?);
        }),
    ]
}

/// Tested copies, part 2.
fn group_2() -> Vec<(&'static str, String)> {
    vec![
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, omega_matter};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.5}", omega_matter(&model, 1.0)?);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, omega_dark_energy};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.5}", omega_dark_energy(&model, 1.0)?);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, omega_photon};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.5}", omega_photon(&model, 1.0)?);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, omega_neutrino};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.5}", omega_neutrino(&model, 1.0)?);
        }),
    ]
}

/// Tested copies, part 3.
fn group_3() -> Vec<(&'static str, String)> {
    vec![
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, omega_curvature};
            let model = Cosmology::new(
                70.0_f64,
                0.3,
                0.6,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.5}", omega_curvature(&model, 1.0)?);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, critical_density};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.4e}", critical_density(&model, 0.0)?);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, dark_energy_density_scale};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::W0Wa { w0: -0.9, wa: 0.1 },
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.5}", dark_energy_density_scale(&model, 1.0)?);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, dark_energy_w};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::W0Wa { w0: -0.9, wa: 0.1 },
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.5}", dark_energy_w(&model, 1.0)?);
        }),
    ]
}

/// Tested copies, part 4.
fn group_4() -> Vec<(&'static str, String)> {
    vec![
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, hubble_distance};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.2}", hubble_distance(&model));
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, comoving_distance};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.2}", comoving_distance(&model, 1.0)?);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, transverse_comoving_distance};
            let model = Cosmology::new(
                70.0_f64,
                0.3,
                0.6,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.2}", transverse_comoving_distance(&model, 1.0)?);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, luminosity_distance};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.2}", luminosity_distance(&model, 1.0)?);
        }),
    ]
}

/// Tested copies, part 5.
fn group_5() -> Vec<(&'static str, String)> {
    vec![
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, angular_diameter_distance};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.2}", angular_diameter_distance(&model, 1.0)?);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, comoving_distance_between};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.2}", comoving_distance_between(&model, 0.5, 1.0)?);
        }),
        example!({
            use ricemath_cosmo::{
                Cosmology, DarkEnergy, Radiation, angular_diameter_distance_between,
            };
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!(
                "{:.2}",
                angular_diameter_distance_between(&model, 0.5, 1.0)?
            );
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, distance_modulus};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.3}", distance_modulus(&model, 1.0)?);
        }),
    ]
}

/// Tested copies, part 6, first half.
fn group_6a() -> Vec<(&'static str, String)> {
    vec![
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, proper_kpc_per_arcmin};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.3}", proper_kpc_per_arcmin(&model, 1.0)?);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, proper_kpc_per_arcsec};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.3}", proper_kpc_per_arcsec(&model, 1.0)?);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, lookback_time_between};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.3}", lookback_time_between(&model, 0.5, 1.0)?);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, survey_comoving_volume};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.4e}", survey_comoving_volume(&model, 0.5, 1.0, 100.0)?);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, luminosity_erg_s};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.4e}", luminosity_erg_s(&model, 1.0, 1.0e-13)?);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, flux_erg_s_cm2};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.4e}", flux_erg_s_cm2(&model, 1.0, 1.0e45)?);
        }),
    ]
}

/// Tested copies, part 6, second half.
fn group_6() -> Vec<(&'static str, String)> {
    vec![
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, band_luminosity_erg_s};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.4e}", band_luminosity_erg_s(&model, 1.0, 1.0e-13, 1.7)?);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, comoving_kpc_per_arcmin};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.3}", comoving_kpc_per_arcmin(&model, 1.0)?);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, comoving_volume};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.4e}", comoving_volume(&model, 1.0)?);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, differential_comoving_volume};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.4e}", differential_comoving_volume(&model, 1.0)?);
        }),
    ]
}

/// Tested copies, part 7.
fn group_7() -> Vec<(&'static str, String)> {
    vec![
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, hubble_time};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.3}", hubble_time(&model));
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, lookback_time};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.3}", lookback_time(&model, 1.0)?);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, age};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.3}", age(&model, 0.0)?);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, redshift_at_comoving_distance};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.4}", redshift_at_comoving_distance(&model, 3000.0)?);
        }),
    ]
}

/// Tested copies, part 8.
fn group_8() -> Vec<(&'static str, String)> {
    vec![
        example!({
            use ricemath_cosmo::{
                Cosmology, DarkEnergy, Radiation, redshift_at_luminosity_distance,
            };
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.4}", redshift_at_luminosity_distance(&model, 6000.0)?);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, redshift_at_distance_modulus};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.4}", redshift_at_distance_modulus(&model, 44.0)?);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, redshift_at_lookback_time};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.4}", redshift_at_lookback_time(&model, 7.0)?);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, redshift_at_age};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.4}", redshift_at_age(&model, 6.0)?);
        }),
    ]
}

/// Tested copies, part 9.
fn group_9() -> Vec<(&'static str, String)> {
    vec![
        example!({
            use ricemath_cosmo::batch::e_function_batch;
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            let redshifts = [0.0, 1.0, 2.0];
            let mut out = [Ok(0.0); 3];
            e_function_batch(&model, &redshifts, &mut out)?;
            println!("{:.4} {:.4} {:.4}", out[0]?, out[1]?, out[2]?);
        }),
        example!({
            use ricemath_cosmo::batch::inv_e_function_batch;
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            let redshifts = [0.0, 1.0, 2.0];
            let mut out = [Ok(0.0); 3];
            inv_e_function_batch(&model, &redshifts, &mut out)?;
            println!("{:.4} {:.4} {:.4}", out[0]?, out[1]?, out[2]?);
        }),
        example!({
            use ricemath_cosmo::batch::hubble_parameter_batch;
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            let redshifts = [0.0, 1.0, 2.0];
            let mut out = [Ok(0.0); 3];
            hubble_parameter_batch(&model, &redshifts, &mut out)?;
            println!("{:.4} {:.4} {:.4}", out[0]?, out[1]?, out[2]?);
        }),
    ]
}

/// Rust snippets paired with the worked examples page.
fn worked_examples() -> Vec<(&'static str, String)> {
    vec![
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, luminosity_distance};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.1} Mpc", luminosity_distance(&model, 1.0)?);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, lookback_time};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!("{:.3} Gyr", lookback_time(&model, 1.0)?);
        }),
        example!({
            use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, survey_comoving_volume};
            let model = Cosmology::flat(
                70.0_f64,
                0.3,
                DarkEnergy::Lambda,
                Radiation::new(2.725, 3.046),
            )?;
            println!(
                "{:.4e} Mpc^3",
                survey_comoving_volume(&model, 0.5, 1.0, 100.0)?
            );
        }),
    ]
}

/// Split README.md into the pairs (rust block, text block that follows it).
fn readme_pairs(readme: &str) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    for part in readme.split("```rust\n").skip(1) {
        let Some((code, rest)) = part.split_once("\n```\n") else {
            continue;
        };
        // Signature blocks have no output block after them.
        let Some(after) = rest.trim_start().strip_prefix("```text\n") else {
            continue;
        };
        let output = after.split("```").next().unwrap_or_default();
        pairs.push((code.to_string(), output.to_string()));
    }
    pairs
}

// Given the README examples, when the tests run, then each example runs and gives the printed result.
#[test]
fn readme_examples_run_and_print_the_shown_result() {
    let readme = include_str!("../README.md");
    // The formatter adds a comma before a closing bracket. Ignore it in the comparison.
    let compact = |text: &str| {
        let text: String = text.split_whitespace().collect();
        text.replace(",)", ")").replace(",}", "}")
    };
    let pairs = readme_pairs(readme);
    let tested = tested_examples();
    assert_eq!(pairs.len(), tested.len(), "number of README examples");
    let mut faults = Vec::new();
    for (i, ((code, shown), (copy, printed))) in pairs.iter().zip(tested.iter()).enumerate() {
        if compact(code) != compact(copy) {
            faults.push(format!("example {i}: code differs from its tested copy"));
        }
        if shown.trim() != printed.trim() {
            faults.push(format!("example {i}: printed {printed:?}"));
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

// Given the worked examples page, when its Rust blocks run, then each matches its shown result.
#[test]
fn worked_examples_run_and_print_the_shown_result() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/pages");
    if !std::path::Path::new(folder).is_dir() {
        eprintln!("docs/pages is not in the package: worked examples are not checked here");
        return;
    }
    let page = std::fs::read_to_string(format!("{folder}/examples.md"))
        .expect("worked examples page exists");
    let mut pairs = Vec::new();
    for part in page.split("```rust\n").skip(1) {
        let Some((code, rest)) = part.split_once("\n```\n") else {
            continue;
        };
        let Some(after) = rest.split_once("```text\n").map(|(_, after)| after) else {
            continue;
        };
        let output = after.split("```").next().unwrap_or_default();
        pairs.push((code.to_string(), output.to_string()));
    }
    let worked = worked_examples();
    let compact = |text: &str| {
        let text: String = text.split_whitespace().collect();
        text.replace(",)", ")").replace(",}", "}")
    };
    assert_eq!(pairs.len(), worked.len(), "worked example count");
    for (i, ((code, shown), (copy, printed))) in pairs.iter().zip(worked.iter()).enumerate() {
        assert_eq!(compact(code), compact(copy), "worked example {i} code");
        assert_eq!(shown.trim(), printed.trim(), "worked example {i} output");
    }
}

// Given the crate root, when its function re-exports are read, then each has one index row with a link.
#[test]
fn readme_indexes_every_root_function() {
    let root = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
    let exports = root
        .split("// Root-level re-exports of the functions.")
        .nth(1);
    assert!(exports.is_some());
    for export in exports
        .into_iter()
        .flat_map(|text| text.split("pub use ").skip(1))
    {
        let names = export
            .split('{')
            .nth(1)
            .and_then(|text| text.split('}').next());
        assert!(names.is_some());
        for name in names.into_iter().flat_map(|text| text.split(',')) {
            let name = name.trim();
            if !name.is_empty() {
                assert_eq!(
                    readme
                        .matches(&format!("- [`{name}`](#{name}): returns "))
                        .count(),
                    1,
                    "{name}"
                );
                assert_eq!(
                    readme.matches(&format!("\n### `{name}`\n")).count(),
                    1,
                    "{name}"
                );
            }
        }
    }
}

// Given the six guide pages, when their Rust blocks change, then matching tests run them.
#[test]
fn guide_rust_blocks_match_executable_tests() -> Result<(), Box<dyn core::error::Error>> {
    let source = include_str!("doc_examples.rs");
    for page in [
        "hubble-expansion-and-density-parameters",
        "cosmological-distances-from-redshift",
        "distance-modulus-and-angular-scale",
        "comoving-volume-from-redshift",
        "lookback-time-and-universe-age",
        "redshift-from-distance-or-time",
    ] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("docs/guide")
            .join(format!("{page}.md"));
        let guide = std::fs::read_to_string(path)?;
        for (index, block) in guide.split("```rust\n").skip(1).enumerate() {
            let name = format!("fn {}_block_{}()", page.replace('-', "_"), index + 1);
            let test_body = source
                .split(&name)
                .nth(1)
                .and_then(|text| text.split_once('{').map(|(_, body)| body))
                .and_then(|text| text.split("\n}").next());
            assert!(test_body.is_some(), "missing test: {name}");
            let compact = |text: &str| text.split_whitespace().collect::<String>();
            assert_eq!(
                compact(block.split("```").next().unwrap_or_default()),
                compact(test_body.unwrap_or_default()),
                "{page} block {}",
                index + 1
            );
        }
        assert!(guide.contains("```rust\n"), "no example: {page}");
    }
    Ok(())
}

// Given a checked model, when the guide example runs, then quantities print and edge checks pass.
#[test]
fn hubble_expansion_and_density_parameters_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cosmo::{
        Cosmology, DarkEnergy, Radiation, critical_density, e_function, hubble_parameter,
        omega_matter,
    };
    use std::io::Write;
    let radiation = Radiation::new(2.725, 3.046); // K and massless-neutrino count
    let model = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, radiation)?;
    let z = 1.0; // dimensionless; H0 above is in km/s/Mpc, temperature in K
    writeln!(
        std::io::stdout(),
        "E={} H={} km/s/Mpc Omega_m={} rho_c={} kg/m^3",
        e_function(&model, z)?,
        hubble_parameter(&model, z)?,
        omega_matter(&model, z)?,
        critical_density(&model, z)?
    )?;
    assert_eq!(e_function(&model, 0.0)?, 1.0);
    Ok::<(), Box<dyn core::error::Error>>(())
}

// Given a checked model, when the guide example runs, then quantities print and edge checks pass.
#[test]
fn cosmological_distances_from_redshift_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cosmo::{
        Cosmology, DarkEnergy, Radiation, angular_diameter_distance,
        angular_diameter_distance_between, comoving_distance, luminosity_distance,
        transverse_comoving_distance,
    };
    use std::io::Write;
    let model = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
    let z = 1.0; // dimensionless; H0 above is in km/s/Mpc
    writeln!(
        std::io::stdout(),
        "D_C={} Mpc D_M={} Mpc D_L={} Mpc D_A={} Mpc D_A12={} Mpc",
        comoving_distance(&model, z)?,
        transverse_comoving_distance(&model, z)?,
        luminosity_distance(&model, z)?,
        angular_diameter_distance(&model, z)?,
        angular_diameter_distance_between(&model, z, 2.0)?
    )?;
    assert_eq!(comoving_distance(&model, 0.0)?, 0.0);
    Ok::<(), Box<dyn core::error::Error>>(())
}

// Given a checked model, when the guide example runs, then quantities print and edge checks pass.
#[test]
fn distance_modulus_and_angular_scale_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cosmo::{
        Cosmology, DarkEnergy, Error, Radiation, comoving_kpc_per_arcmin, distance_modulus,
        proper_kpc_per_arcmin,
    };
    use std::io::Write;
    let model = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
    let z = 1.0; // dimensionless; H0 above is in km/s/Mpc
    writeln!(
        std::io::stdout(),
        "m-M={} mag proper={} kpc/arcmin comoving={} kpc/arcmin",
        distance_modulus(&model, z)?,
        proper_kpc_per_arcmin(&model, z)?,
        comoving_kpc_per_arcmin(&model, z)?
    )?;
    let zero_modulus = distance_modulus(&model, 0.0);
    assert!(matches!(zero_modulus, Err(Error::NoValue { .. })));
    assert_eq!(proper_kpc_per_arcmin(&model, 0.0)?, 0.0);
    Ok::<(), Box<dyn core::error::Error>>(())
}

// Given a checked model, when the guide example runs, then quantities print and edge checks pass.
#[test]
fn comoving_volume_from_redshift_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cosmo::{
        Cosmology, DarkEnergy, Error, Radiation, comoving_volume, differential_comoving_volume,
    };
    use std::io::Write;
    let model = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
    let z = 1.0; // dimensionless; H0 above is in km/s/Mpc
    writeln!(
        std::io::stdout(),
        "V={} Mpc^3 dV/(dz dOmega)={} Mpc^3/sr",
        comoving_volume(&model, z)?,
        differential_comoving_volume(&model, z)?
    )?;
    assert_eq!(comoving_volume(&model, 0.0)?, 0.0);
    let negative_redshift = comoving_volume(&model, -1.0);
    assert!(matches!(negative_redshift, Err(Error::InvalidInput { .. })));
    Ok::<(), Box<dyn core::error::Error>>(())
}

// Given a checked model, when the guide example runs, then times print and edge checks pass.
#[test]
fn lookback_time_and_universe_age_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, age, hubble_time, lookback_time};
    use std::io::Write;
    let model = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
    let z = 1.0; // dimensionless; H0 above is in km/s/Mpc
    writeln!(
        std::io::stdout(),
        "t_H={} Gyr lookback={} Gyr age={} Gyr",
        hubble_time(&model),
        lookback_time(&model, z)?,
        age(&model, z)?
    )?;
    assert_eq!(lookback_time(&model, 0.0)?, 0.0);
    assert!(age(&model, 0.0)? > age(&model, z)?);
    Ok::<(), Box<dyn core::error::Error>>(())
}

// Given a checked model, when the guide example runs, then round trips recover the redshift.
#[test]
fn redshift_from_distance_or_time_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_cosmo::{
        Cosmology, DarkEnergy, Error, Radiation, lookback_time, luminosity_distance,
        redshift_at_age, redshift_at_lookback_time, redshift_at_luminosity_distance,
    };
    use std::io::Write;
    let model = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
    let t_gyr = lookback_time(&model, 1.0)?; // Gyr
    let d_mpc = luminosity_distance(&model, 1.0)?; // Mpc
    let z_time = redshift_at_lookback_time(&model, t_gyr)?;
    let z_dist = redshift_at_luminosity_distance(&model, d_mpc)?;
    writeln!(
        std::io::stdout(),
        "z from time={z_time} z from distance={z_dist}"
    )?;
    assert!((z_time - 1.0).abs() < 1e-9);
    assert!((z_dist - 1.0).abs() < 1e-9);
    assert_eq!(redshift_at_lookback_time(&model, 0.0)?, 0.0);
    let zero_age = redshift_at_age(&model, 0.0);
    assert!(matches!(zero_age, Err(Error::InvalidInput { .. })));
    Ok::<(), Box<dyn core::error::Error>>(())
}

// Given README and guide pages, when links are read, then each relative file link resolves.
#[test]
fn readme_and_guide_links_resolve() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        pages.push(entry?.path());
    }
    for page in pages {
        let text = std::fs::read_to_string(&page)?;
        let dir = page.parent().unwrap_or(root);
        for part in text.split("](").skip(1) {
            let target = part.split(')').next().unwrap_or_default();
            let file = target.split('#').next().unwrap_or_default();
            if file.is_empty() || file.contains("://") {
                continue;
            }
            assert!(dir.join(file).exists(), "{} -> {target}", page.display());
        }
    }
    Ok(())
}
