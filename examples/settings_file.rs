//! Reads a file `ricemath.yml` with the standard library and applies its section `cosmo`.
use ricemath_cosmo::settings::{Settings, comoving_distance_with};
use std::io::Write;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut out = std::io::stdout();
    let mut settings = Settings::DEFAULT;
    if let Ok(text) = std::fs::read_to_string("ricemath.yml") {
        let n = settings.apply_yaml(&text)?;
        writeln!(out, "applied {n} lines")?;
    }
    for (name, value) in std::env::vars() {
        settings.apply_env_var(&name, &value)?;
    }
    writeln!(out, "fingerprint {:016x}", settings.fingerprint())?;
    writeln!(out, "{:.3} Mpc", comoving_distance_with(&settings, 1.0)?)?;
    Ok(())
}
