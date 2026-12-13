//! Each C example of docs/c-api.md is compiled and run, and its output equals the text block after it.

use std::path::{Path, PathBuf};
use std::process::Command;

type TestResult<T> = Result<T, Box<dyn core::error::Error>>;

const PRELUDE_MARK: &str = "<!-- example prelude -->";

/// One fenced block of the page: its kind, its body and the line before it.
struct Block {
    kind: String,
    body: String,
    before: String,
}

fn blocks(page: &str) -> Vec<Block> {
    let mut out = Vec::new();
    let mut previous = String::new();
    let mut open: Option<Block> = None;
    for line in page.lines() {
        if let Some(kind) = line.strip_prefix("```") {
            match open.take() {
                Some(done) => out.push(done),
                None => {
                    open = Some(Block {
                        kind: kind.to_string(),
                        body: String::new(),
                        before: previous.clone(),
                    });
                }
            }
        } else if let Some(block) = open.as_mut() {
            if !block.body.is_empty() || !line.is_empty() {
                if !block.body.is_empty() {
                    block.body.push('\n');
                }
                block.body.push_str(line);
            }
        } else if !line.is_empty() {
            previous = line.to_string();
        }
    }
    out
}

/// Returns the static library, built in debug mode when no library exists yet.
fn library(root: &Path) -> TestResult<PathBuf> {
    let release = root.join("target/release/libricemath_interp_capi.a");
    let debug = root.join("target/debug/libricemath_interp_capi.a");
    if release.exists() {
        return Ok(release);
    }
    if !debug.exists() {
        let status = Command::new("cargo")
            .args([
                "build",
                "--offline",
                "--locked",
                "-p",
                "ricemath-interp-capi",
            ])
            .current_dir(root)
            .status()?;
        assert!(status.success(), "cargo build of the C library failed");
    }
    Ok(debug)
}

#[test]
fn c_examples_print_the_text_block_after_them() -> TestResult<()> {
    // Given docs/c-api.md, when each C block followed by a text block is built and run,
    // then its output equals that text block.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let page = std::fs::read_to_string(root.join("docs/c-api.md"))?;
    let all = blocks(&page);
    let prelude = all
        .iter()
        .find(|b| b.kind == "c" && b.before == PRELUDE_MARK)
        .ok_or("no example prelude block")?;
    let lib = library(&root)?;
    let dir = std::env::temp_dir().join(format!("ricemath-c-doc-{}", std::process::id()));
    std::fs::create_dir_all(&dir)?;
    let mut ran = 0;
    for (k, block) in all.iter().enumerate() {
        let Some(next) = all.get(k + 1) else { break };
        if block.kind != "c" || block.before == PRELUDE_MARK || next.kind != "text" {
            continue;
        }
        let source = if block.body.contains("int main") {
            block.body.clone()
        } else {
            format!(
                "{}\n\nint main(void) {{\n{}\n    return 0;\n}}\n",
                prelude.body, block.body
            )
        };
        let file = dir.join(format!("example{k}.c"));
        let exe = dir.join(format!("example{k}"));
        std::fs::write(&file, source)?;
        let built = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
            .arg(root.join("capi/include"))
            .arg(&file)
            .arg(&lib)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&exe)
            .output()?;
        assert!(
            built.status.success(),
            "{}",
            String::from_utf8_lossy(&built.stderr)
        );
        let run = Command::new(&exe).output()?;
        assert!(run.status.success(), "example {k} failed");
        let got = String::from_utf8(run.stdout)?;
        assert_eq!(got.trim_end(), next.body, "example {k} of docs/c-api.md");
        ran += 1;
    }
    std::fs::remove_dir_all(&dir)?;
    assert!(ran >= 19, "only {ran} C examples ran");
    Ok(())
}

#[test]
fn every_function_section_has_the_promised_parts() -> TestResult<()> {
    // Given docs/c-api.md, when each function section is read, then it has plain words, call, inputs,
    // result, errors, example and method in this order.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let page = std::fs::read_to_string(root.join("docs/c-api.md"))?;
    let start = page.find("\n## Functions").ok_or("no Functions")?;
    let end = page.find("\n## Errors").ok_or("no Errors")?;
    let parts: Vec<&str> = page
        .get(start..end)
        .ok_or("bad range")?
        .split("\n### ")
        .skip(1)
        .collect();
    assert!(parts.len() >= 17, "only {} function sections", parts.len());
    for part in parts {
        let mut at = 0;
        for label in [
            "**In plain words:**",
            "**Call:**",
            "**Inputs:**",
            "**Result:**",
            "**Errors:**",
            "**Example:**",
            "**Method:**",
        ] {
            let next = part.find(label).ok_or_else(|| format!("{label} missing"))?;
            assert!(
                next >= at,
                "{label} is out of order in {}",
                part.lines().next().unwrap_or("")
            );
            at = next;
        }
    }
    Ok(())
}
