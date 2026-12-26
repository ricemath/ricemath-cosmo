//! The example of docs/guide/numbers-with-an-uncertainty.md runs and prints the shown output.
//! Given the guide page, when its Rust example runs, then the text it prints equals the page.

use core::fmt::Write as _;
use ricemath_cosmo::{Cosmology, DarkEnergy, Measured, MeasuredCosmology, Radiation};

const PAGE: &str = include_str!("../docs/guide/numbers-with-an-uncertainty.md");

/// The Rust example of the page, as a run that gives its output.
fn run_example() -> Result<String, Box<dyn core::error::Error>> {
    let mut out = String::new();
    {
        let model = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::NONE)?;
        let plain = ricemath_cosmo::comoving_distance(&model, 0.5)?;
        writeln!(out, "{plain}")?;
        let measured_model = MeasuredCosmology::exact(model);
        let z = Measured::new(0.5, 0.01)?;
        let result = ricemath_cosmo::comoving_distance_u(&measured_model, z)?;
        writeln!(out, "{result}")?;
        let near = Measured::new(0.01, 0.01)?;
        let warned = ricemath_cosmo::comoving_distance_u(&measured_model, near)?;
        writeln!(out, "{warned}")?;
    }
    Ok(out)
}

/// Return the text of the fenced block that follows the line `marker`.
fn block_after<'a>(page: &'a str, marker: &str, fence: &str) -> Option<&'a str> {
    let rest = page.split(marker).nth(1)?;
    let rest = rest.split(fence).nth(1)?;
    rest.split("```").next()
}

#[test]
fn the_guide_example_prints_the_shown_output() -> Result<(), Box<dyn core::error::Error>> {
    let shown = block_after(PAGE, "Output (Rust):", "```text").ok_or("no output block")?;
    assert_eq!(shown.trim(), run_example()?.trim());
    Ok(())
}

#[test]
fn the_guide_example_code_is_the_tested_code() {
    let code = block_after(PAGE, "<!-- example-rust -->", "```rust").unwrap_or("");
    let compact: String = code.split_whitespace().collect();
    for part in [
        "Cosmology::flat(70.0_f64,0.3,DarkEnergy::Lambda,Radiation::NONE)?",
        "comoving_distance(&model,0.5)?",
        "MeasuredCosmology::exact(model)",
        "Measured::new(0.5,0.01)?",
        "comoving_distance_u(&measured_model,z)?",
        "Measured::new(0.01,0.01)?",
    ] {
        assert!(compact.contains(part), "missing {part}");
    }
}

#[test]
fn the_guide_puts_the_nothing_changes_section_second() {
    let heads: Vec<&str> = PAGE.lines().filter(|l| l.starts_with("## ")).collect();
    assert_eq!(
        heads.get(1),
        Some(&"## Without uncertainty nothing changes")
    );
}
