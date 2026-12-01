//! Checks `docs/validation/` against `spec/*.yaml`, the validation report and the fixtures.
//!
//! The pages are text. This file parses the YAML and the one-entry-per-line JSON with
//! string splits, so the check adds no dependency.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

const O_TEXT: &str =
    "high-precision oracle, mpmath at 60 digits, with the generator's route S agreement";
const X_TEXT: &str = "cross-implementation, scipy and numpy float64";
const P_TEXT: &str = "properties (`mono` column, closed-form models, twin column)";
const MEASURED: &str = "The numbers come from `docs/validation-report.json`, which the gate \
     regenerates and compares, and a row passes when its error is at most `k` in these units.";
const HEADER: &str = "| function | type | rows | error rows | worst (eps * scale) | k range |";

const SECTIONS: [&str; 4] = [
    "## What each function computes",
    "## Where this comes from",
    "## How we know it is right",
    "## Measured",
];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn page_label(stem: &str) -> String {
    format!("docs/validation/{stem}.md")
}

fn read_page(stem: &str) -> String {
    let label = page_label(stem);
    match fs::read_to_string(root().join(&label)) {
        Ok(text) => text,
        Err(_) => panic!("{label} missing line: (file is absent)"),
    }
}

fn require_contains(label: &str, page: &str, line: &str) {
    if !page.contains(line) {
        panic!("{label} missing line: {line}");
    }
}

struct Citation {
    source: String,
    /// Text after `locator:` in the spec, quotes included.
    locator: String,
    read: String,
}

struct Route {
    letter: String,
    what: String,
    test: String,
}

struct Spec {
    stem: String,
    functions: Vec<String>,
    summary: String,
    formula: String,
    range_note: String,
    signatures: Vec<String>,
    fixture_file: String,
    citations: Vec<Citation>,
    routes: Vec<Route>,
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
    /// Fixture file name, then function name.
    counts: HashMap<String, HashMap<String, Counts>>,
    reexports: Vec<String>,
}

fn unquote(line: &str) -> String {
    let start = line.find('"').unwrap_or_else(|| panic!("no quote in {line}")) + 1;
    let end = line.rfind('"').unwrap_or_else(|| panic!("no quote in {line}"));
    line[start..end].to_string()
}

fn key_rest<'a>(line: &'a str, key: &str) -> &'a str {
    line.strip_prefix(key).unwrap_or_else(|| panic!("missing {key} in {line}")).trim()
}

fn parse_spec(text: &str, stem: &str) -> Spec {
    let mut functions = Vec::new();
    let mut summary = String::new();
    let mut formula = String::new();
    let mut range_note = String::new();
    let mut signatures = Vec::new();
    let mut fixture_file = String::new();
    let mut sources = Vec::new();
    let mut locators = Vec::new();
    let mut reads = Vec::new();
    let mut routes: Vec<Route> = Vec::new();
    let mut in_sig = false;
    for line in text.lines() {
        if in_sig {
            if line.starts_with(' ') || line.starts_with('\t') {
                signatures.push(line.trim().to_string());
                continue;
            }
            in_sig = false;
        }
        let trimmed = line.trim();
        let body = trimmed.strip_prefix("- ").unwrap_or(trimmed);
        if let Some(rest) = body.strip_prefix("functions:") {
            functions = rest
                .trim()
                .trim_start_matches('[')
                .trim_end_matches(']')
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        } else if body.starts_with("summary:") {
            summary = unquote(body);
        } else if body.starts_with("formula:") {
            formula = unquote(body);
        } else if body.starts_with("range_note:") {
            range_note = unquote(body);
        } else if body.starts_with("signatures:") {
            in_sig = true;
        } else if body.starts_with("fixture:") {
            fixture_file = key_rest(body, "fixture:").split_whitespace().next().unwrap().to_string();
        } else if body.starts_with("source:") {
            sources.push(unquote(body));
        } else if body.starts_with("locator:") {
            locators.push(key_rest(body, "locator:").to_string());
        } else if body.starts_with("read:") {
            reads.push(key_rest(body, "read:").to_string());
        } else if body.starts_with("route:") {
            routes.push(Route {
                letter: key_rest(body, "route:").to_string(),
                what: String::new(),
                test: String::new(),
            });
        } else if body.starts_with("what:") {
            routes.last_mut().unwrap().what = unquote(body);
        } else if body.starts_with("test:") {
            routes.last_mut().unwrap().test = key_rest(body, "test:").to_string();
        }
    }
    assert!(!summary.is_empty(), "{stem}: summary");
    assert!(!formula.is_empty(), "{stem}: formula");
    assert!(!range_note.is_empty(), "{stem}: range_note");
    assert!(!signatures.is_empty(), "{stem}: signatures");
    assert!(!fixture_file.is_empty(), "{stem}: fixture");
    assert_eq!(sources.len(), locators.len(), "{stem}: locators");
    assert_eq!(sources.len(), reads.len(), "{stem}: reads");
    assert!(!sources.is_empty(), "{stem}: citations");
    assert_eq!(routes.len(), 3, "{stem}: routes");
    let citations = sources
        .into_iter()
        .zip(locators)
        .zip(reads)
        .map(|((source, locator), read)| Citation { source, locator, read })
        .collect();
    Spec {
        stem: stem.to_string(),
        functions,
        summary,
        formula,
        range_note,
        signatures,
        fixture_file,
        citations,
        routes,
    }
}

fn json_field<'a>(line: &'a str, key: &str) -> &'a str {
    let pat = format!("\"{key}\":");
    let start = line.find(&pat).unwrap_or_else(|| panic!("missing {key} in {line}")) + pat.len();
    let rest = line[start..].trim_start();
    if let Some(quoted) = rest.strip_prefix('"') {
        let end = quoted.find('"').unwrap_or_else(|| panic!("open string in {line}"));
        &quoted[..end]
    } else {
        let end = rest.find([',', '}']).unwrap_or_else(|| panic!("open field in {line}"));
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
            rows: rows_text.parse().unwrap_or_else(|_| panic!("rows in {line}")),
            error_rows: error_text.parse().unwrap_or_else(|_| panic!("error_rows in {line}")),
            rows_text,
            error_text,
            worst: json_field(line, "worst").to_string(),
        });
    }
    entries
}

fn reexported_functions(text: &str) -> Vec<String> {
    const SKIP: &[&str] = &["Error", "Float", "Cosmology", "DarkEnergy", "Radiation"];
    let mut names = Vec::new();
    let mut buf = String::new();
    let mut inside = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("pub use ") {
            inside = true;
            buf.clear();
        }
        if !inside {
            continue;
        }
        buf.push_str(trimmed);
        if !trimmed.ends_with(';') {
            buf.push(' ');
            continue;
        }
        inside = false;
        let body = if let Some(start) = buf.find('{') {
            let end = buf.rfind('}').expect("pub use brace");
            buf[start + 1..end].to_string()
        } else {
            buf.trim().trim_end_matches(';').rsplit("::").next().unwrap_or("").to_string()
        };
        for part in body.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
            if part.is_empty() || SKIP.contains(&part) {
                continue;
            }
            names.push(part.to_string());
        }
    }
    names.sort();
    names.dedup();
    names
}

fn index_fixture(path: &Path) -> HashMap<String, Counts> {
    let text = fs::read_to_string(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let mut lines = text.lines().filter(|l| !l.is_empty() && !l.starts_with('#'));
    let header = lines.next().unwrap_or_else(|| panic!("no header in {}", path.display()));
    let cols: Vec<&str> = header.split('\t').collect();
    let col = |name: &str| {
        cols.iter().position(|c| *c == name).unwrap_or_else(|| panic!("{name} in {}", path.display()))
    };
    let i_fn = col("function");
    let file_name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
    let i_err = col(if file_name.starts_with("inverse") { "z" } else { "o" });
    let i_k = col("k");
    let mut map: HashMap<String, Counts> = HashMap::new();
    for line in lines {
        let cells: Vec<&str> = line.split('\t').collect();
        let name = cells[i_fn].to_string();
        let k: u64 = cells[i_k].parse().unwrap_or_else(|_| panic!("bad k in {line}"));
        let entry = map.entry(name).or_insert_with(|| Counts {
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
    let root = root();
    let mut stems = Vec::new();
    for ent in fs::read_dir(root.join("spec")).unwrap() {
        let name = ent.unwrap().file_name();
        let name = name.to_str().unwrap();
        if let Some(stem) = name.strip_suffix(".yaml") {
            stems.push(stem.to_string());
        }
    }
    stems.sort();
    assert_eq!(stems.len(), 15, "spec/*.yaml");
    let specs: Vec<Spec> = stems
        .iter()
        .map(|stem| {
            let text = fs::read_to_string(root.join(format!("spec/{stem}.yaml"))).unwrap();
            parse_spec(&text, stem)
        })
        .collect();
    let report = fs::read_to_string(root.join("docs/validation-report.json")).unwrap();
    let entries = parse_report(&report);
    let lib = fs::read_to_string(root.join("src/lib.rs")).unwrap();
    let reexports = reexported_functions(&lib);
    let mut counts: HashMap<String, HashMap<String, Counts>> = HashMap::new();
    for spec in &specs {
        for kind in ["f64", "f32"] {
            let file = typed_fixture(&spec.fixture_file, kind);
            if !counts.contains_key(&file) {
                counts.insert(file.clone(), index_fixture(&root.join("tests/fixtures").join(&file)));
            }
        }
    }
    World { specs, entries, counts, reexports }
}

fn spec_for<'a>(world: &'a World, name: &str) -> &'a Spec {
    world
        .specs
        .iter()
        .find(|s| s.functions.iter().any(|f| f == name))
        .unwrap_or_else(|| panic!("spec/*.yaml missing line: {name}"))
}

fn counts_for<'a>(world: &'a World, spec: &Spec, name: &str, kind: &str) -> &'a Counts {
    let file = typed_fixture(&spec.fixture_file, kind);
    let label = page_label(&spec.stem);
    world.counts[&file].get(name).unwrap_or_else(|| panic!("{label} missing line: no rows for {name} {kind}"))
}

fn report_line(entry: &Entry, counts: &Counts) -> String {
    format!(
        "| {} | {} | {} | {} | {} | {}..{} |",
        entry.name, entry.kind, entry.rows_text, entry.error_text, entry.worst, counts.k_min, counts.k_max
    )
}

#[test]
fn every_function_has_a_page() {
    let world = load();
    assert_eq!(world.reexports.len(), 31, "src/lib.rs function re-exports");
    let mut listed = Vec::new();
    for spec in &world.specs {
        let label = page_label(&spec.stem);
        let page = read_page(&spec.stem);
        let title = format!("# {}", spec.stem);
        let mut prev: Option<usize> = None;
        for heading in std::iter::once(title.as_str()).chain(SECTIONS) {
            let pos = page.lines().position(|l| l == heading);
            match (prev, pos) {
                (_, None) | (Some(_), Some(0)) => panic!("{label} missing line: {heading}"),
                (Some(p), Some(q)) if q <= p => panic!("{label} missing line: {heading}"),
                (_, Some(q)) => prev = Some(q),
            }
        }
        let head = page.split("## Where this comes from").next().unwrap();
        require_contains(&label, head, &spec.summary);
        require_contains(&label, head, &spec.formula);
        require_contains(&label, head, &spec.range_note);
        require_contains(&label, head, "Unit:");
        for sig in &spec.signatures {
            require_contains(&label, head, sig);
        }
        for function in &spec.functions {
            assert!(!listed.contains(function), "{function} is listed twice");
            listed.push(function.clone());
            require_contains(&label, &page, &format!("`{function}`"));
        }
    }
    listed.sort();
    assert_eq!(listed, world.reexports);
    let readme = fs::read_to_string(root().join("docs/validation/README.md"))
        .unwrap_or_else(|_| panic!("docs/validation/README.md missing line: (file is absent)"));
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
        let page = read_page(&spec.stem);
        for citation in &spec.citations {
            require_contains(&label, &page, &citation.source);
            require_contains(&label, &page, &format!("- locator: {}", citation.locator));
            require_contains(&label, &page, &format!("- read: {}", citation.read));
        }
    }
}

#[test]
fn routes_are_listed() {
    let world = load();
    for spec in &world.specs {
        let label = page_label(&spec.stem);
        let page = read_page(&spec.stem);
        require_contains(&label, &page, O_TEXT);
        require_contains(&label, &page, X_TEXT);
        require_contains(&label, &page, P_TEXT);
        for route in &spec.routes {
            require_contains(&label, &page, &format!("- {} = ", route.letter));
            require_contains(&label, &page, &route.what);
            require_contains(&label, &page, &route.test);
            let path = root().join(&route.test);
            if !path.is_file() {
                panic!("{label} missing line: {} (file is absent)", route.test);
            }
        }
    }
}

#[test]
fn report_lines_match() {
    let world = load();
    let mut keys: Vec<(String, String)> =
        world.entries.iter().map(|e| (e.name.clone(), e.kind.clone())).collect();
    keys.sort();
    let mut expect = Vec::new();
    for name in &world.reexports {
        expect.push((name.clone(), "f32".to_string()));
        expect.push((name.clone(), "f64".to_string()));
    }
    expect.sort();
    assert_eq!(keys, expect, "report entries are the 31 functions at f32 and f64");
    for entry in &world.entries {
        let spec = spec_for(&world, &entry.name);
        let label = page_label(&spec.stem);
        let page = read_page(&spec.stem);
        require_contains(&label, &page, HEADER);
        require_contains(&label, &page, MEASURED);
        let counts = counts_for(&world, spec, &entry.name, &entry.kind);
        require_contains(&label, &page, &report_line(entry, counts));
    }
}

#[test]
fn row_counts_match_the_fixtures() {
    let world = load();
    for entry in &world.entries {
        let spec = spec_for(&world, &entry.name);
        let label = page_label(&spec.stem);
        let counts = counts_for(&world, spec, &entry.name, &entry.kind);
        assert_eq!(
            counts.rows, entry.rows,
            "{label} missing line: | {} | {} | {} |", entry.name, entry.kind, entry.rows_text
        );
        assert_eq!(
            counts.error_rows, entry.error_rows,
            "{label} missing line: | {} | {} | error_rows {} |",
            entry.name, entry.kind, entry.error_text
        );
    }
}
