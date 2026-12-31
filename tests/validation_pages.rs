//! Checks validation pages against specs, the report, and generated fixtures.
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
#[path = "../examples/support/validation_pages.rs"]
mod validation_pages;
const O_TEXT: &str =
    "high-precision oracle, mpmath at 60 digits, with the generator's route S agreement";
const X_TEXT: &str = "cross-implementation, scipy and numpy float64";
const P_TEXT: &str = "properties (`mono` column, closed-form models, twin column)";
const MEASURED: &str = concat!(
    "The numbers come from `docs/validation-report.json`, which the gate ",
    "regenerates and compares, and a row passes when its error is at most `k` in these units."
);
const HEADER: &str = "| function | type | rows | error rows | worst (eps * scale) | k range |";
const SECTIONS: [&str; 4] = [
    "## What each function computes",
    "## Where this comes from",
    "## How we know it is right",
    "## Measured",
];
const F64_DERIVED: [&str; 6] = [
    "proper_kpc_per_arcsec",
    "lookback_time_between",
    "survey_comoving_volume",
    "luminosity_erg_s",
    "flux_erg_s_cm2",
    "band_luminosity_erg_s",
];
/// Functions in the report whose reference rows are in `tests/data/`, not in `tests/fixtures/`.
const DATA_REPORTED: [&str; 7] = [
    "power_spectrum_eh98",
    "sigma8_from_amplitude",
    "amplitude_from_sigma8",
    "recombination_redshift_hs96",
    "drag_redshift_eh98",
    "transfer_eh98",
    "transfer_eh98_nowiggle",
];
/// The halo functions: checked by `tests/halo.rs` against `tests/data/halo.tsv`; they have no
/// fixture rows and no validation page yet (`docs/validation/` is outside the row that adds them).
const HALO_FUNCTIONS: [&str; 10] = [
    "virial_overdensity_bn98",
    "halo_radius_kpc",
    "halo_mass_msun",
    "nfw_density_msun_kpc3",
    "nfw_enclosed_mass_msun",
    "nfw_circular_velocity_km_s",
    "nfw_potential_km2_s2",
    "nfw_convert_concentration",
    "halo_concentration",
    "halo_multiplicity",
];
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}
fn read_at(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).unwrap_or_else(|_| panic!("{rel} missing line: absent"))
}
fn page_label(stem: &str) -> String {
    format!("docs/validation/{stem}.md")
}
fn require_contains(label: &str, hay: &str, line: &str) {
    assert!(hay.contains(line), "{label} missing line: {line}");
}
struct Spec {
    stem: String,
    functions: Vec<String>,
    required_text: Vec<String>,
    fixture_file: String,
    citations: Vec<[String; 3]>,
    routes: Vec<[String; 3]>,
}
struct Entry {
    name: String,
    kind: String,
    rows_text: String,
    error_text: String,
    rows: u64,
    error_rows: u64,
    worst: String,
}
struct Counts {
    rows: u64,
    error_rows: u64,
    k_min: u64,
    k_max: u64,
}
struct World {
    specs: Vec<Spec>,
    entries: Vec<Entry>,
    counts: HashMap<String, HashMap<String, Counts>>,
    reexports: Vec<String>,
}
fn unquote(line: &str) -> String {
    line.trim_matches('"').to_string()
}
fn vals<'a>(text: &'a str, key: &str) -> Vec<&'a str> {
    text.lines()
        .filter_map(|line| {
            let line = line.trim();
            line.strip_prefix("- ")
                .unwrap_or(line)
                .strip_prefix(key)
                .map(str::trim)
        })
        .collect()
}
fn one<'a>(text: &'a str, key: &str) -> &'a str {
    vals(text, key)[0]
}
fn name_list(value: &str) -> Vec<String> {
    let inner = value.trim().trim_matches(['[', ']']);
    inner.split(',').map(|s| s.trim().to_string()).collect()
}
fn signatures_of(text: &str) -> Vec<String> {
    text.lines()
        .skip_while(|line| !line.starts_with("signatures:"))
        .skip(1)
        .take_while(|line| line.starts_with([' ', '\t']))
        .map(|line| line.trim().to_string())
        .collect()
}
fn parse_spec(text: &str, stem: &str) -> Spec {
    let triples = |keys: [&str; 3]| {
        let [a, b, c] = keys.map(|key| vals(text, key));
        assert_eq!(a.len(), b.len(), "{stem}: {}", keys[1]);
        assert_eq!(a.len(), c.len(), "{stem}: {}", keys[2]);
        a.iter()
            .zip(b)
            .zip(c)
            .map(|((a, b), c)| [a.to_string(), b.to_string(), c.to_string()])
            .collect::<Vec<_>>()
    };
    let mut citations = triples(["source:", "locator:", "read:"]);
    for citation in &mut citations {
        citation[0] = unquote(&citation[0]);
    }
    let mut routes = triples(["route:", "what:", "test:"]);
    assert_eq!(routes.len(), 3, "{stem}: routes");
    for route in &mut routes {
        route[1] = unquote(&route[1]);
    }
    let mut required_text = signatures_of(text);
    for key in ["summary:", "formula:", "range_note:"] {
        required_text.push(unquote(one(text, key)));
    }
    Spec {
        stem: stem.to_string(),
        functions: name_list(one(text, "functions:")),
        required_text,
        fixture_file: one(text, "fixture:")
            .split_whitespace()
            .next()
            .expect("fixture")
            .to_string(),
        citations,
        routes,
    }
}
fn json_field<'a>(line: &'a str, key: &str) -> &'a str {
    let pat = format!("\"{key}\":");
    let start = line.find(&pat).unwrap_or_else(|| panic!("missing {key}")) + pat.len();
    let rest = line[start..].trim_start();
    if let Some(quoted) = rest.strip_prefix('"') {
        let end = quoted.find('"').expect("string");
        &quoted[..end]
    } else {
        let end = rest.find([',', '}']).expect("field");
        rest[..end].trim()
    }
}
fn parse_report(text: &str) -> Vec<Entry> {
    let mut entries = Vec::new();
    for line in text.lines() {
        if !line.contains("\"name\"") {
            continue;
        }
        let rows_text = json_field(line, "rows").to_string();
        let error_text = json_field(line, "error_rows").to_string();
        entries.push(Entry {
            name: json_field(line, "name").to_string(),
            kind: json_field(line, "type").to_string(),
            rows: rows_text.parse().expect("rows"),
            error_rows: error_text.parse().expect("error_rows"),
            rows_text,
            error_text,
            worst: json_field(line, "worst").to_string(),
        });
    }
    entries
}
fn generated_number_forms() -> Vec<String> {
    let mut names = Vec::new();
    for entry in fs::read_dir(root().join("src/generated")).expect("generated sources") {
        let path = entry.expect("generated entry").path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let text = fs::read_to_string(path).expect("generated source");
        if !text.starts_with("// @generated by tools/gen_number_forms.py.") {
            continue;
        }
        names.extend(text.lines().filter_map(|line| {
            let name = line.strip_prefix("pub fn ")?.split('(').next()?;
            (name.ends_with("_f32") || name.ends_with("_ratio")).then(|| name.to_string())
        }));
    }
    names
}
fn reexported_functions(text: &str) -> Vec<String> {
    const SKIP: &[&str] = &[
        "Error",
        "Float",
        "Cosmology",
        "DarkEnergy",
        "Radiation",
        "ExactNumber",
        "Fraction",
    ];
    let generated = generated_number_forms();
    let mut names = Vec::new();
    let exports = text
        .lines()
        .filter(|line| !line.trim().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n");
    for statement in exports.split("pub use ").skip(1) {
        let statement = statement.split(';').next().expect("re-export").trim();
        if statement.starts_with("uncertain::") {
            continue;
        }
        let body = if let Some((_, group)) = statement.split_once('{') {
            group.trim_end_matches('}').to_string()
        } else {
            statement.rsplit("::").next().unwrap().to_string()
        };
        names.extend(
            body.split(',')
                .map(str::trim)
                .filter(|name| !name.is_empty() && !SKIP.contains(name))
                .filter(|name| !name.ends_with("_u") && !name.ends_with("_propagate"))
                .filter(|name| !generated.iter().any(|generated| generated == name))
                .map(str::to_string),
        );
    }
    names.sort();
    names.dedup();
    names
}
fn index_fixture(path: &Path) -> HashMap<String, Counts> {
    let text = fs::read_to_string(path).expect("fixture");
    let mut lines = text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'));
    let cols: Vec<&str> = lines.next().expect("header").split('\t').collect();
    let at = |name: &str| cols.iter().position(|c| *c == name).expect(name);
    let i_fn = at("function");
    let file = path.file_name().unwrap().to_str().unwrap();
    let err = if file.starts_with("inverse") {
        "z"
    } else {
        "o"
    };
    let i_err = at(err);
    let mut map = HashMap::new();
    for line in lines {
        let cells: Vec<&str> = line.split('\t').collect();
        let k: u64 = cells[at("k")].parse().expect("k");
        let entry = map.entry(cells[i_fn].to_string()).or_insert(Counts {
            rows: 0,
            error_rows: 0,
            k_min: k,
            k_max: k,
        });
        entry.rows += 1;
        if cells[i_err] == "-" {
            entry.error_rows += 1;
        }
        entry.k_min = entry.k_min.min(k);
        entry.k_max = entry.k_max.max(k);
    }
    map
}
fn typed_fixture(base: &str, kind: &str) -> String {
    if kind == "f32" {
        base.replacen(".tsv", "_f32.tsv", 1)
    } else {
        base.to_string()
    }
}
fn load() -> World {
    let mut stems: Vec<String> = fs::read_dir(root().join("spec"))
        .unwrap()
        .map(|ent| ent.unwrap().file_name())
        .filter_map(|name| {
            name.to_str()
                .unwrap()
                .strip_suffix(".yaml")
                .map(str::to_string)
        })
        .collect();
    stems.sort();
    let reexports = reexported_functions(&read_at("src/lib.rs"));
    let mut specs = Vec::new();
    for stem in &stems {
        let text = read_at(&format!("spec/{stem}.yaml"));
        let spec = parse_spec(&text, stem);
        // The uncertain_* specs use the mpmath reference table, not a scipy fixture pair.
        if !stem.starts_with("uncertain_") && spec.functions.iter().all(|f| reexports.contains(f)) {
            specs.push(spec);
        }
    }
    assert_eq!(specs.len(), 15, "spec/*.yaml with root re-exports");
    // The entries of the functions checked against `tests/data/` have no fixture page.
    let mut entries = parse_report(&read_at("docs/validation-report.json"));
    entries.retain(|e| !DATA_REPORTED.contains(&e.name.as_str()));
    let mut counts = HashMap::new();
    for spec in &specs {
        for kind in ["f64", "f32"] {
            let file = typed_fixture(&spec.fixture_file, kind);
            counts.entry(file.clone()).or_insert_with(|| {
                let path = root().join("tests/fixtures").join(&file);
                index_fixture(&path)
            });
        }
    }
    World {
        specs,
        entries,
        counts,
        reexports,
    }
}
fn spec_for<'a>(world: &'a World, name: &str) -> &'a Spec {
    world
        .specs
        .iter()
        .find(|s| s.functions.iter().any(|f| f == name))
        .expect("spec owns the function")
}
fn counts_for<'a>(world: &'a World, spec: &Spec, name: &str, kind: &str) -> &'a Counts {
    let file = typed_fixture(&spec.fixture_file, kind);
    let label = page_label(&spec.stem);
    world.counts[&file]
        .get(name)
        .unwrap_or_else(|| panic!("{label} missing line: {name} {kind}"))
}
fn report_line(entry: &Entry, counts: &Counts) -> String {
    let name = &entry.name;
    let kind = &entry.kind;
    let rows = &entry.rows_text;
    let errors = &entry.error_text;
    let worst = &entry.worst;
    format!(
        "| {name} | {kind} | {rows} | {errors} | {worst} | {}..{} |",
        counts.k_min, counts.k_max
    )
}
fn require_order(label: &str, page: &str, title: &str) {
    let mut prev = None;
    for heading in core::iter::once(title).chain(SECTIONS) {
        let pos = page.lines().position(|line| line == heading);
        match (prev, pos) {
            (_, None) => panic!("{label} missing line: {heading}"),
            (Some(was), Some(at)) if at <= was => panic!("{label} missing line: {heading}"),
            (_, Some(at)) => prev = Some(at),
        }
    }
}
#[test]
fn every_function_has_a_page() {
    let world = load();
    assert_eq!(world.reexports.len(), 47, "src/lib.rs function re-exports");
    let mut listed = Vec::new();
    for spec in &world.specs {
        let label = page_label(&spec.stem);
        let page = read_at(&label);
        require_order(&label, &page, &format!("# {}", spec.stem));
        let head = page.split("## Where this comes from").next().unwrap();
        require_contains(&label, head, "Unit:");
        for text in &spec.required_text {
            require_contains(&label, head, text);
        }
        for function in &spec.functions {
            assert!(!listed.contains(function), "{function} is listed twice");
            listed.push(function.clone());
            require_contains(&label, &page, &format!("`{function}`"));
        }
    }
    listed.sort();
    let paged: Vec<String> = world
        .reexports
        .iter()
        .filter(|name| !HALO_FUNCTIONS.contains(&name.as_str()))
        .cloned()
        .collect();
    assert_eq!(listed, paged);
    let readme = read_at("docs/validation/README.md");
    for spec in &world.specs {
        let link = format!("({}.md)", spec.stem);
        require_contains("docs/validation/README.md", &readme, &link);
    }
}
#[test]
fn citations_are_copied() {
    let world = load();
    for spec in &world.specs {
        let label = page_label(&spec.stem);
        let page = read_at(&label);
        for [source, locator, read] in &spec.citations {
            require_contains(&label, &page, source);
            let locator = format!("- locator: {locator}");
            let read = format!("- read: {read}");
            require_contains(&label, &page, &locator);
            require_contains(&label, &page, &read);
        }
    }
}
#[test]
fn routes_are_listed() {
    let world = load();
    for spec in &world.specs {
        let label = page_label(&spec.stem);
        let page = read_at(&label);
        require_contains(&label, &page, O_TEXT);
        require_contains(&label, &page, X_TEXT);
        require_contains(&label, &page, P_TEXT);
        for [letter, what, test] in &spec.routes {
            require_contains(&label, &page, &format!("- {letter} = "));
            require_contains(&label, &page, what);
            require_contains(&label, &page, test);
            assert!(root().join(test).is_file(), "{label} missing line: {test}");
        }
    }
}
#[test]
fn report_lines_match() {
    let world = load();
    // The derived f64-only functions have no fixture rows; tests/parameter_sets.rs checks them.
    let plain: Vec<&String> = world
        .reexports
        .iter()
        .filter(|name| {
            !F64_DERIVED.contains(&name.as_str()) && !HALO_FUNCTIONS.contains(&name.as_str())
        })
        .collect();
    assert_eq!(world.entries.len(), plain.len() * 2);
    for name in plain {
        for kind in ["f32", "f64"] {
            let found = world
                .entries
                .iter()
                .any(|e| e.name == *name && e.kind == kind);
            assert!(found, "{name} {kind}");
        }
    }
    for entry in &world.entries {
        let spec = spec_for(&world, &entry.name);
        let label = page_label(&spec.stem);
        let page = read_at(&label);
        require_contains(&label, &page, HEADER);
        require_contains(&label, &page, MEASURED);
        let line = report_line(entry, counts_for(&world, spec, &entry.name, &entry.kind));
        require_contains(&label, &page, &line);
    }
}

#[test]
fn refresh_measured_tolerance_range() {
    // Given a page from the original grid and a regenerated tolerance range,
    // when its measured rows are refreshed, then the reported failing row matches.
    let world = load();
    let entry = world
        .entries
        .iter()
        .find(|entry| entry.name == "omega_matter" && entry.kind == "f64")
        .unwrap();
    let counts = Counts {
        rows: 360,
        error_rows: 5,
        k_min: 16,
        k_max: 32,
    };
    let line = report_line(entry, &counts);
    let page = read_at("docs/validation/density_parameters.md");
    assert!(!page.contains(&line));
    let refreshed = validation_pages::refresh_page(&page, core::slice::from_ref(&line));
    require_contains("refreshed density_parameters", &refreshed, &line);
    assert_eq!(refreshed.lines().count(), page.lines().count());
    assert_eq!(
        validation_pages::refresh_page(&refreshed, &[line]),
        refreshed
    );
}

#[test]
fn refresh_preserves_prose_other_functions_and_precisions() {
    let old = "| omega_matter | f64 | 360 | 5 | 1.667e0 | 16..16 |";
    let new = old.replace("16..16", "16..32");
    let untouched = "| omega_matter | f32 | 360 | 5 | 1.444e0 | 16..16 |";
    let other = "| omega_matter_extra | f64 | 1 | 0 | 0 | 16..16 |";
    let page = format!(
        "# density_parameters\n{old}\n## Measured\n{old}\n{untouched}\n{other}\n## Notes\n{old}\n"
    );
    let expected = format!(
        "# density_parameters\n{old}\n## Measured\n{new}\n{untouched}\n{other}\n## Notes\n{old}\n"
    );
    assert_eq!(validation_pages::refresh_page(&page, &[new]), expected);
    assert_eq!(validation_pages::refresh_page(&page, &[]), page);
}
#[test]
fn row_counts_match_the_fixtures() {
    let world = load();
    for entry in &world.entries {
        let spec = spec_for(&world, &entry.name);
        let label = page_label(&spec.stem);
        let counts = counts_for(&world, spec, &entry.name, &entry.kind);
        let line = report_line(entry, counts);
        assert_eq!(counts.rows, entry.rows, "{label} missing line: {line}");
        assert_eq!(
            counts.error_rows, entry.error_rows,
            "{label} missing line: {line}"
        );
    }
}

#[test]
fn page_scan_excludes_generated_forms_but_keeps_handwritten_suffixes() {
    let names = reexported_functions(
        "pub use hubble::{e_function, e_function_ratio};\n\
         pub use custom::{handwritten_f32, handwritten_ratio};",
    );
    assert_eq!(
        names,
        ["e_function", "handwritten_f32", "handwritten_ratio"]
    );
}
