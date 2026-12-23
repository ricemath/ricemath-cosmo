//! Every public function of `src/` is a row of `docs/uncertainty-scope.md`, with a scope or a reason.
#[path = "plain_api/sig.rs"]
mod plain_api;

use std::fs;
use std::path::Path;

#[test]
fn every_public_function_is_in_the_scope_table() -> Result<(), Box<dyn core::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let doc = fs::read_to_string(root.join("docs/uncertainty-scope.md"))?;
    let mut missing = Vec::new();
    for sig in plain_api::rust_signatures(root)? {
        let name = sig
            .split("fn ")
            .nth(1)
            .and_then(|s| s.split(['<', '(']).next())
            .unwrap_or("");
        let row = format!("| `{name}` | ");
        let ok = doc.lines().any(|l| {
            l.starts_with(&row) && (l.contains("| in scope |") || l.contains("| not in scope |"))
        });
        if !ok {
            missing.push(name.to_string());
        }
    }
    assert!(
        missing.is_empty(),
        "not in docs/uncertainty-scope.md: {missing:?}"
    );
    Ok(())
}
