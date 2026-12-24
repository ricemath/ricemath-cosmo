//! The observer conveniences added with the named parameter sets: plain calls on one model.
use ricemath_cosmo::{
    Cosmology, DarkEnergy, Radiation, band_luminosity_erg_s, flux_erg_s_cm2, lookback_time_between,
    luminosity_erg_s, proper_kpc_per_arcsec, survey_comoving_volume,
};
use std::io::Write;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut out = std::io::stdout();
    let m = Cosmology::flat(
        70.0_f64,
        0.3,
        DarkEnergy::Lambda,
        Radiation::new(2.725, 3.046),
    )?;
    writeln!(out, "{:.3}", proper_kpc_per_arcsec(&m, 1.0)?)?;
    writeln!(out, "{:.3}", lookback_time_between(&m, 0.5, 1.0)?)?;
    writeln!(out, "{:.4e}", survey_comoving_volume(&m, 0.5, 1.0, 100.0)?)?;
    writeln!(out, "{:.4e}", luminosity_erg_s(&m, 1.0, 1.0e-13)?)?;
    writeln!(out, "{:.4e}", flux_erg_s_cm2(&m, 1.0, 1.0e45)?)?;
    writeln!(out, "{:.4e}", band_luminosity_erg_s(&m, 1.0, 1.0e-13, 1.7)?)?;
    Ok(())
}
