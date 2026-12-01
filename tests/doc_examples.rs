//! Executable README examples and checks for the documented public function index.

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_cosmo::Error> {
    use ricemath_cosmo::{Cosmology, DarkEnergy, Error, Radiation, luminosity_distance};
    let model = Cosmology::flat(
        70.0_f64,
        0.3,
        DarkEnergy::Lambda,
        Radiation::new(2.725, 3.046),
    )?;
    let distance_mpc = luminosity_distance(&model, 1.0)?;
    assert!(distance_mpc.is_finite());
    assert!(distance_mpc > 0.0);
    Ok::<(), Error>(())
}

// Given the crate root, when its function re-exports are read, then each has one index row.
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
                    readme.matches(&format!("| `{name}` | ")).count(),
                    1,
                    "{name}"
                );
            }
        }
    }
}

// Given the README example, when edited, then its executable test stays identical.
#[test]
fn readme_rust_blocks_match_executable_tests() {
    let readme = include_str!("../README.md");
    let blocks: Vec<_> = readme.split("```rust\n").skip(1).collect();
    assert_eq!(blocks.len(), 1);
    let source = include_str!("doc_examples.rs");
    let test_body = source
        .split("fn readme_quick_start_block_1()")
        .nth(1)
        .and_then(|text| text.split_once('{').map(|(_, body)| body))
        .and_then(|text| text.split("\n}").next());
    assert!(test_body.is_some());
    let compact = |text: &str| text.split_whitespace().collect::<String>();
    for block in blocks {
        let body = block.split("```").next().unwrap_or_default();
        assert_eq!(body.lines().count(), 10);
        assert_eq!(compact(body), compact(test_body.unwrap_or_default()));
    }
}

// Given the four guide pages, when their Rust blocks change, then matching tests run them.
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
        Cosmology, DarkEnergy, Error, Radiation, lookback_time, luminosity_distance, redshift_at_age,
        redshift_at_lookback_time, redshift_at_luminosity_distance,
    };
    use std::io::Write;
    let model = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
    let t_gyr = lookback_time(&model, 1.0)?; // Gyr
    let d_mpc = luminosity_distance(&model, 1.0)?; // Mpc
    let z_time = redshift_at_lookback_time(&model, t_gyr)?;
    let z_dist = redshift_at_luminosity_distance(&model, d_mpc)?;
    writeln!(
        std::io::stdout(),
        "z from time={} z from distance={}",
        z_time,
        z_dist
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
