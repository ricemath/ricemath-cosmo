//! Reads the C header from the sources.
use super::sig::Res;
use std::fs;
use std::path::Path;

/// One normalised line per function of the C header.
pub(crate) fn c_signatures(root: &Path) -> Res<Vec<String>> {
    let text = fs::read_to_string(root.join("capi/include/ricemath_cosmo.h"))?;
    let mut out = Vec::new();
    let mut buf = String::new();
    for line in text.lines() {
        let t = line.trim();
        if buf.is_empty() && !(t.contains("rm_cosmo_") && t.contains('(')) {
            continue;
        }
        if buf.is_empty()
            && (t.starts_with("typedef")
                || t.starts_with('#')
                || t.starts_with("//")
                || t.starts_with('*')
                || t.starts_with("/*"))
        {
            continue;
        }
        buf.push(' ');
        buf.push_str(t);
        if t.ends_with(';') {
            out.push(format!(
                "capi {}",
                buf.split_whitespace().collect::<Vec<_>>().join(" ")
            ));
            buf.clear();
        }
    }
    Ok(out)
}
