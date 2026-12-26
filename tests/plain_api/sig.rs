//! Reads the public Rust signatures and the C header from the sources.
use std::fs;
use std::path::Path;

pub(crate) type Res<T> = Result<T, Box<dyn core::error::Error>>;

/// The source files whose public functions are pinned (the batch and SIMD code is not scalar API).
const SOURCES: [&str; 14] = [
    "constants",
    "density",
    "distance",
    "hubble",
    "inverse",
    "inverse_time",
    "model",
    "power_spectrum",
    "recombination",
    "scale",
    "time",
    "transfer_eh98",
    "transverse",
    "volume",
];

/// One normalised line per public function of `src/`: `src/<file>.rs <signature>`.
pub(crate) fn rust_signatures(root: &Path) -> Res<Vec<String>> {
    let mut out = Vec::new();
    for name in SOURCES {
        let path = format!("src/{name}.rs");
        let text = fs::read_to_string(root.join(&path))?;
        let mut lines = text.lines();
        while let Some(line) = lines.next() {
            let t = line.trim_start();
            if !(t.starts_with("pub fn ") || t.starts_with("pub const fn ")) {
                continue;
            }
            let mut sig = t.to_string();
            while !sig.contains('{') {
                match lines.next() {
                    Some(next) => {
                        sig.push(' ');
                        sig.push_str(next.trim());
                    }
                    None => break,
                }
            }
            let head = sig.split('{').next().unwrap_or("");
            let words: Vec<&str> = head.split_whitespace().collect();
            out.push(format!(
                "{path} {}",
                words.join(" ").replace("( ", "(").replace(", )", ")")
            ));
        }
    }
    Ok(out)
}
