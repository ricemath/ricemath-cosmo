//! Reads a file `ricemath.yml` with the standard library and applies its section `cosmo`.
use ricemath_cosmo::settings::{Settings, comoving_distance_with};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut settings = Settings::DEFAULT;
    if let Ok(text) = std::fs::read_to_string("ricemath.yml") {
        let n = settings.apply_yaml(&text)?;
        println!("applied {n} lines");
    }
    for (name, value) in std::env::vars() {
        settings.apply_env_var(&name, &value)?;
    }
    println!("fingerprint {:016x}", settings.fingerprint());
    println!("{:.3} Mpc", comoving_distance_with(&settings, 1.0)?);
    Ok(())
}
