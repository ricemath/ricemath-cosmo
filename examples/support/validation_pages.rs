//! Refresh measured table rows while preserving the rest of each validation page.

/// Replace measured rows by function and precision, leaving other page text intact.
pub(crate) fn refresh_page(page: &str, measured: &[String]) -> String {
    let mut in_measured = false;
    let mut output = String::new();
    for line in page.lines() {
        if line.starts_with("## ") {
            in_measured = line == "## Measured";
        }
        let replacement = in_measured.then(|| {
            measured.iter().find(|row| {
                let prefix = row.split('|').take(3).collect::<Vec<_>>().join("|") + "|";
                line.starts_with(&prefix)
            })
        });
        output.push_str(replacement.flatten().map_or(line, String::as_str));
        output.push('\n');
    }
    output
}
