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
fn guide_rust_blocks_match_executable_tests() -> Result<(), Box<dyn std::error::Error>> {
    let source = include_str!("doc_examples.rs");
    for page in [
        "hubble-expansion-and-density-parameters",
        "cosmological-distances-from-redshift",
        "distance-modulus-and-angular-scale",
        "comoving-volume-from-redshift",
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
