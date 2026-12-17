"""Write tests/doc_examples.rs from the examples in .scratch/examples.json."""

import json
from pathlib import Path

ex = json.loads(Path(".scratch/examples.json").read_text())
src = Path("tests/doc_examples.rs").read_text()
tail = src[src.index("// Given the six guide pages") :]
entries = [
    "        example!({\n"
    + "\n".join("            " + line for line in code.splitlines())
    + "\n        }),"
    for code in ex
]
head = """//! Executable README examples and checks for the documented public function index.
//!
//! Each example block of README.md is a tested copy: the macro `example!` holds the same code,
//! runs it, captures what `println!` writes and gives the code text and the output.
//! `readme_examples_run_and_print_the_shown_result` compares both with the README.

thread_local! {
    static CAPTURE: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// Write to the capture buffer of this thread. It replaces `println!` in this file.
macro_rules! println {
    ($($arg:tt)*) => {{
        let line = format!($($arg)*);
        CAPTURE.with(|buffer| {
            let mut buffer = buffer.borrow_mut();
            buffer.push_str(&line);
            buffer.push('\\n');
        });
    }};
}

/// Run the code of one README example, as text and as a run.
/// Give the code as text and the captured output.
macro_rules! example {
    ({ $($body:tt)* }) => {{
        CAPTURE.with(|buffer| buffer.borrow_mut().clear());
        let run = || -> Result<(), Box<dyn std::error::Error>> {
            $($body)*
            Ok(())
        };
        run().unwrap();
        (stringify!($($body)*), CAPTURE.with(|buffer| buffer.borrow().clone()))
    }};
}

/// The tested copies of the README examples, in the order of README.md.
fn tested_examples() -> Vec<(&'static str, String)> {
    vec![
""" + "\n".join(entries) + """
    ]
}

/// Split README.md into the pairs (rust block, text block that follows it).
fn readme_pairs(readme: &str) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    for part in readme.split("```rust\\n").skip(1) {
        let Some((code, rest)) = part.split_once("\\n```\\n") else {
            continue;
        };
        // Signature blocks have no output block after them.
        let Some(after) = rest.trim_start().strip_prefix("```text\\n") else {
            continue;
        };
        let output = after.split("```").next().unwrap_or_default();
        pairs.push((code.to_string(), output.to_string()));
    }
    pairs
}

// Given the README examples, when the tests run, then each example runs and gives the \
printed result.
#[test]
fn readme_examples_run_and_print_the_shown_result() {
    let readme = include_str!("../README.md");
    let compact = |text: &str| text.split_whitespace().collect::<String>();
    let pairs = readme_pairs(readme);
    let tested = tested_examples();
    assert_eq!(pairs.len(), tested.len(), "number of README examples");
    let mut faults = Vec::new();
    for (i, ((code, shown), (copy, printed))) in pairs.iter().zip(tested.iter()).enumerate() {
        if compact(code) != compact(copy) {
            faults.push(format!("example {i}: code differs from its tested copy"));
        }
        if shown.trim() != printed.trim() {
            faults.push(format!("example {i}: printed {printed:?}"));
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

// Given the crate root, when its function re-exports are read, then each has one index row \
with a link.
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
                    readme.matches(&format!("| [`{name}`](#{name}) | ")).count(),
                    1,
                    "{name}"
                );
                assert_eq!(readme.matches(&format!("\\n### `{name}`\\n")).count(), 1, "{name}");
            }
        }
    }
}

"""
Path("tests/doc_examples.rs").write_text(head + tail)
