//! The examples of docs/c-api.md: each one is compiled with the C library, run, and compared with the text of the page.

use std::fs;
use std::path::PathBuf;
#[cfg(all(unix, not(target_env = "musl")))]
use std::process::Command;

#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

type Checked<T> = Result<T, String>;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn page() -> Checked<String> {
    fs::read_to_string(root().join("docs/c-api.md")).map_err(|e| e.to_string())
}

/// Returns the lines of the part of the page from `title` to the next `## ` header.
fn part<'a>(text: &'a str, title: &str) -> Checked<Vec<&'a str>> {
    let lines: Vec<&str> = text.lines().collect();
    let start = lines
        .iter()
        .position(|l| *l == title)
        .ok_or(format!("no section {title}"))?;
    let rest = lines.get(start + 1..).ok_or("section is empty")?;
    let end = rest
        .iter()
        .position(|l| l.starts_with("## "))
        .unwrap_or(rest.len());
    Ok(rest.get(..end).ok_or("bad section end")?.to_vec())
}

/// Finds the first fenced block after `from` with the info string `info`: (lines, index of the closing fence).
fn block<'a>(lines: &[&'a str], from: usize, info: &str) -> Option<(Vec<&'a str>, usize)> {
    let fence = format!("```{info}");
    let open = from + lines.get(from..)?.iter().position(|l| *l == fence)?;
    let body = lines.get(open + 1..)?;
    let close = open + 1 + body.iter().position(|l| *l == "```")?;
    Some((lines.get(open + 1..close)?.to_vec(), close))
}

#[cfg(all(unix, not(target_env = "musl")))]
fn library() -> Checked<PathBuf> {
    let target =
        std::env::var("CARGO_TARGET_DIR").map_or_else(|_| root().join("target"), PathBuf::from);
    let lib = target.join("release/libricemath_cosmo_capi.a");
    if !lib.exists() {
        let ok = Command::new("cargo")
            .args([
                "build",
                "--release",
                "--offline",
                "--locked",
                "-p",
                "ricemath-cosmo-capi",
            ])
            .current_dir(root())
            .status()
            .map_err(|e| e.to_string())?
            .success();
        if !ok {
            return Err("cargo build of the C library failed".to_string());
        }
    }
    Ok(lib)
}

#[cfg(all(unix, not(target_env = "musl")))]
fn compile_and_run(name: &str, source: &str) -> Checked<Vec<String>> {
    let dir =
        std::env::temp_dir().join(format!("ricemath-cosmo-page-{name}-{}", std::process::id()));
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let c = dir.join("a.c");
    let exe = dir.join("a");
    fs::write(&c, source).map_err(|e| e.to_string())?;
    let build = Command::new("cc")
        .args(["-std=c99", "-I"])
        .arg(root().join("capi/include"))
        .arg(&c)
        .arg(library()?)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()
        .map_err(|e| e.to_string())?;
    if !build.status.success() {
        return Err(String::from_utf8_lossy(&build.stderr).into_owned());
    }
    let run = Command::new(&exe).output().map_err(|e| e.to_string())?;
    let _ = fs::remove_dir_all(&dir);
    if !run.status.success() {
        return Err("the example program failed".to_string());
    }
    Ok(String::from_utf8_lossy(&run.stdout)
        .lines()
        .map(str::to_string)
        .collect())
}

// Given the Functions section, when the C example of each function is compiled and run, then it prints the text after it.
// The set-up (includes, `check` and the models) is the block after the label `**Set-up:**` on the page itself.
#[test]
fn function_examples_print_the_text_of_the_page() -> Checked<()> {
    let text = page()?;
    let lines = part(&text, "## Functions")?;
    let setup_at = lines
        .iter()
        .position(|l| *l == "**Set-up:**")
        .ok_or("the Functions section has no **Set-up:** block")?;
    let (setup, _) = block(&lines, setup_at, "c").ok_or("the set-up has no C code block")?;
    let mut source = format!("{}\nint main(void)\n{{\n", setup.join("\n"));
    let mut expected: Vec<String> = Vec::new();
    let mut at = 0;
    let mut count = 0;
    while let Some(i) = lines
        .get(at..)
        .and_then(|r| r.iter().position(|l| *l == "**Example:**"))
    {
        let from = at + i;
        let Some((code, close)) = block(&lines, from, "c") else {
            at = from + 1; // The model example has no code block of its own.
            continue;
        };
        let (out, end) = block(&lines, close + 1, "text").ok_or("example has no output block")?;
        source.push_str("{\n");
        source.push_str(&code.join("\n"));
        source.push_str("\n}\n");
        expected.extend(out.iter().map(ToString::to_string));
        count += 1;
        at = end;
    }
    source.push_str("return 0;\n}\n");
    assert!(
        count >= 36,
        "the page has an example for each function (found {count})"
    );
    #[cfg(all(unix, not(target_env = "musl")))]
    {
        if !tool_present::tool_present("cc", "--version") {
            return Ok(());
        }
        assert_eq!(compile_and_run("functions", &source)?, expected);
    }
    #[cfg(not(all(unix, not(target_env = "musl"))))]
    let _ = (&source, &expected);
    Ok(())
}

// Given the Quick start, when each complete program is compiled and run, then it prints the text after it.
#[test]
fn quick_start_programs_print_the_text_of_the_page() -> Checked<()> {
    let text = page()?;
    let lines = part(&text, "## Quick start")?;
    let mut at = 0;
    let mut programs: Vec<(String, Vec<&str>)> = Vec::new();
    while let Some((code, close)) = block(&lines, at, "c") {
        let (out, end) = block(&lines, close + 1, "text").ok_or("program has no output block")?;
        programs.push((format!("{}\n", code.join("\n")), out));
        at = end + 1;
    }
    assert_eq!(
        programs.len(),
        2,
        "a program with a result and a program with an error"
    );
    let example =
        fs::read_to_string(root().join("capi/examples/example.c")).map_err(|e| e.to_string())?;
    let first = block(&lines, 0, "c").ok_or("no program")?.0.join("\n");
    assert_eq!(
        first.trim_end(),
        example.trim_end(),
        "the first program is capi/examples/example.c"
    );
    #[cfg(all(unix, not(target_env = "musl")))]
    {
        if !tool_present::tool_present("cc", "--version") {
            return Ok(());
        }
        for (count, (source, out)) in programs.iter().enumerate() {
            assert_eq!(compile_and_run("quick", source)?, *out, "program {count}");
        }
    }
    Ok(())
}

// Given the C header, when its functions are listed, then each has its own section with the labels of the row.
#[test]
fn each_header_function_has_a_section_with_all_labels() -> Checked<()> {
    let header = fs::read_to_string(root().join("capi/include/ricemath_cosmo.h"))
        .map_err(|e| e.to_string())?;
    let text = page()?;
    let functions = part(&text, "## Functions")?.join("\n");
    let mut count = 0;
    for line in header
        .lines()
        .filter(|l| l.starts_with("int32_t rm_cosmo_"))
    {
        let name = line["int32_t rm_cosmo_".len()..]
            .split('(')
            .next()
            .unwrap_or_default();
        if name.ends_with("_ratio") || name.ends_with("_i64") {
            // Generated form examples prove these signatures; the page explains the forms once.
            let forms = fs::read_to_string(root().join("capi/tests/number_forms_generated.rs"))
                .map_err(|e| e.to_string())?;
            assert!(forms.contains(&format!("rm_cosmo_{name}(")));
            assert!(text.contains("## Number types"));
            continue;
        }
        if name.ends_with("_f32") || name.starts_with("error_kind") || name == "status_name" {
            continue;
        }
        let head = format!("\n### {name} (`rm_cosmo_{name}`)\n");
        let at = functions
            .find(&head)
            .ok_or(format!("no section for {name}"))?;
        let body = functions[at + 1..]
            .split("\n### ")
            .next()
            .unwrap_or_default();
        for label in [
            "**In plain words:**",
            "**Call:**",
            "**Inputs:**",
            "**Result:**",
            "**Errors:**",
            "**Example:**",
            "**Method:**",
        ] {
            assert!(body.contains(label), "{name} has {label}");
        }
        count += 1;
    }
    assert!(
        count >= 37,
        "the header lists the functions (found {count})"
    );
    Ok(())
}
