//! The benchmark report records measurements without testing their timing.
use std::{fs, path::Path};

#[test]
fn benchmark_report_has_all_measurements() -> Result<(), Box<dyn core::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let doc = fs::read_to_string(root.join("docs/benchmarks.md"))?;
    assert!(doc.starts_with("# Benchmarks of the batch API\n"));
    assert!(doc.contains("cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\""));
    assert!(doc.lines().any(|line| line.starts_with("Machine: ")));
    assert!(doc.contains("| model | type | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |"));
    let rows: Vec<Vec<_>> = doc
        .lines()
        .filter(|line| line.starts_with("| Lambda |") || line.starts_with("| W0Wa |"))
        .map(|line| {
            line.split('|')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect()
        })
        .collect();
    assert_eq!(rows.len(), 8);
    for model in ["Lambda", "W0Wa"] {
        for ty in ["f64", "f32"] {
            for lanes in ["1000", "100000"] {
                let matching: Vec<_> = rows
                    .iter()
                    .filter(|row| {
                        row.first() == Some(&model)
                            && row.get(1) == Some(&ty)
                            && row.get(2) == Some(&lanes)
                    })
                    .collect();
                assert_eq!(matching.len(), 1, "{model} {ty} {lanes}");
                for row in matching {
                    assert_eq!(row.len(), 7);
                    for cell in row.iter().skip(3) {
                        let value: f64 = cell.parse()?;
                        assert!(value.is_finite() && value > 0.0);
                    }
                }
            }
        }
    }
    let bench = fs::read_to_string(root.join("benches/batch.rs"))?;
    assert!(bench.contains("inv_e_function_batch"));
    assert!(bench.contains("RICEMATH_COSMO_BATCH_KERNEL"));
    Ok(())
}
