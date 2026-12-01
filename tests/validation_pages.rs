//! Checks `docs/validation/` against `spec/*.yaml`, the validation report and the fixtures.
//! Parsing uses string splits, so the check adds no dependency.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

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
    if !hay.contains(line) {
        panic!("{label} missing line: {line}");
    }
}

struct Citation {
    source: String,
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
    counts: HashMap<String, HashMap<String, Counts>>,
    reexports: Vec<String>,
}

fn unquote(line: &str) -> String {
    let start = line.find('"').expect("quote") + 1;
    let end = line.rfind('"').expect("quote");
    line[start..end].to_string()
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
    vals(text, key)
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("missing {key}"))
}

fn name_list(value: &str) -> Vec<String> {
    value
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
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
    let sources = vals(text, "source:");
    let locators = vals(text, "locator:");
    let reads = vals(text, "read:");
    let letters = vals(text, "route:");
    let whats = vals(text, "what:");
    let tests = vals(text, "test:");
    assert_eq!(sources.len(), locators.len(), "{stem}: locators");
    assert_eq!(sources.len(), reads.len(), "{stem}: reads");
    assert_eq!(letters.len(), 3, "{stem}: routes");
    let citations = sources
        .iter()
        .zip(&locators)
        .zip(&reads)
        .map(|((source, locator), read)| Citation {
            source: unquote(source),
            locator: locator.to_string(),
            read: read.to_string(),
        })
        .collect();
    let routes = letters
        .iter()
        .zip(&whats)
        .zip(&tests)
        .map(|((letter, what), test)| Route {
            letter: letter.to_string(),
            what: unquote(what),
            test: test.to_string(),
        })
        .collect();
    let fixture = one(text, "fixture:");
    Spec {
        stem: stem.to_string(),
        functions: name_list(one(text, "functions:")),
        summary: unquote(one(text, "summary:")),
        formula: unquote(one(text, "formula:")),
        range_note: unquote(one(text, "range_note:")),
        signatures: signatures_of(text),
        fixture_file: fixture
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

fn reexported_functions(text: &str) -> Vec<String> {
    const SKIP: &[&str] = &["Error", "Float", "Cosmology", "DarkEnergy", "Radiation"];
    let mut names = Vec::new();
    for statement in text.split(';') {
        let Some(start) = statement
            .lines()
            .position(|line| line.trim().starts_with("pub use "))
        else {
            continue;
        };
        let statement = statement.lines().skip(start).collect::<String>();
        let body = if let Some((_, group)) = statement.split_once('{') {
            group.trim_end_matches('}').to_string()
        } else {
            statement.rsplit("::").next().unwrap().to_string()
        };
        names.extend(
            body.split(',')
                .map(str::trim)
                .filter(|name| !name.is_empty() && !SKIP.contains(name))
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
    let i_k = at("k");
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
        let k: u64 = cells[i_k].parse().expect("k");
        let entry = map
            .entry(cells[i_fn].to_string())
            .or_insert_with(|| Counts {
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
    assert_eq!(stems.len(), 15, "spec/*.yaml");
    let mut specs = Vec::new();
    for stem in &stems {
        let text = read_at(&format!("spec/{stem}.yaml"));
        specs.push(parse_spec(&text, stem));
    }
    let entries = parse_report(&read_at("docs/validation-report.json"));
    let reexports = reexported_functions(&read_at("src/lib.rs"));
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
    format!(
        "| {} | {} | {} | {} | {} | {}..{} |",
        entry.name,
        entry.kind,
        entry.rows_text,
        entry.error_text,
        entry.worst,
        counts.k_min,
        counts.k_max
    )
}

fn require_order(label: &str, page: &str, title: &str) {
    let mut prev = None;
    for heading in std::iter::once(title).chain(SECTIONS) {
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
    assert_eq!(world.reexports.len(), 31, "src/lib.rs function re-exports");
    let mut listed = Vec::new();
    for spec in &world.specs {
        let label = page_label(&spec.stem);
        let page = read_at(&label);
        require_order(&label, &page, &format!("# {}", spec.stem));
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
        for citation in &spec.citations {
            require_contains(&label, &page, &citation.source);
            let locator = format!("- locator: {}", citation.locator);
            let read = format!("- read: {}", citation.read);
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
        for route in &spec.routes {
            require_contains(&label, &page, &format!("- {} = ", route.letter));
            require_contains(&label, &page, &route.what);
            require_contains(&label, &page, &route.test);
            if !root().join(&route.test).is_file() {
                panic!("{label} missing line: {}", route.test);
            }
        }
    }
}

#[test]
fn report_lines_match() {
    let world = load();
    assert_eq!(world.entries.len(), world.reexports.len() * 2);
    for name in &world.reexports {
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
