//! The C page `docs/c-api.md`: each ```c example is compiled against the C library and run, and its
//! output is compared with the ```text block that follows it. A block without `main` is wrapped in a
//! `main` function with `stdio.h` and the header. The page also keeps its parts in order.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const PAGE: &str = include_str!("../../docs/c-api.md");

const SECTIONS: [&str; 10] = [
    "## Install",
    "## Quick start",
    "## Functions",
    "## Errors",
    "## Number types",
    "## Accuracy",
    "## Release notes",
    "## Help",
    "## Technical notes",
    "<!-- user-page -->",
];

const FUNCTIONS: [&str; 17] = [
    "check_grid",
    "check_values",
    "find_interval",
    "linear_eval",
    "linear_integral",
    "cubic_eval",
    "cubic_integral",
    "cubic_spline_slopes",
    "periodic_spline_slopes",
    "pchip_slopes",
    "akima_slopes",
    "makima_slopes",
    "linear_values_sorted",
    "cubic_values_sorted",
    "bilinear",
    "bicubic_slopes",
    "bicubic",
];

const PARTS: [&str; 7] = [
    "- **In plain words:**",
    "- **Call:**",
    "- **Inputs:**",
    "- **Result:**",
    "- **Errors:**",
    "- **Example:**",
    "- **Method:**",
];

/// Pairs of (C source, expected output) from the page, in order.
fn examples() -> Vec<(String, String)> {
    let lines: Vec<&str> = PAGE.lines().collect();
    let mut pairs = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if lines[i] != "```c" {
            i += 1;
            continue;
        }
        let close = (i + 1..lines.len())
            .find(|&j| lines[j].starts_with("```"))
            .expect("c block is closed");
        let code = lines[i + 1..close].join("\n");
        let mut next = close + 1;
        while next < lines.len() && lines[next].is_empty() {
            next += 1;
        }
        assert_eq!(
            lines.get(next),
            Some(&"```text"),
            "the c block at line {} has no output block",
            i + 1
        );
        let end = (next + 1..lines.len())
            .find(|&j| lines[j].starts_with("```"))
            .expect("text block is closed");
        pairs.push((code, lines[next + 1..end].join("\n")));
        i = end + 1;
    }
    pairs
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// The static library; builds it when the release build is missing.
fn library() -> PathBuf {
    let lib = root().join("target/release/libricemath_interp_capi.a");
    if !lib.exists() {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
        let ok = Command::new(cargo)
            .args([
                "build",
                "--offline",
                "--release",
                "-p",
                "ricemath-interp-capi",
            ])
            .current_dir(root())
            .status()
            .expect("cargo runs")
            .success();
        assert!(
            ok && lib.exists(),
            "the C library is missing: {}",
            lib.display()
        );
    }
    lib
}

#[test]
fn every_c_example_prints_the_output_on_the_page() {
    // Given the C page, when each example is compiled and run, then its output equals the block after it.
    let lib = library();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("c-page-examples");
    fs::create_dir_all(&dir).expect("temporary folder");
    let pairs = examples();
    assert!(
        pairs.len() >= FUNCTIONS.len() + 2,
        "too few examples: {}",
        pairs.len()
    );
    for (n, (code, expected)) in pairs.iter().enumerate() {
        let source = if code.contains("int main") {
            code.clone()
        } else {
            format!(
                "#include <stdio.h>\n#include \"ricemath_interp.h\"\nint main(void)\n{{\n{code}\nreturn 0;\n}}\n"
            )
        };
        let file = dir.join(format!("example{n}.c"));
        let program = dir.join(format!("example{n}"));
        fs::write(&file, source).expect("write source");
        let build = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
            .arg(root().join("capi/include"))
            .arg(&file)
            .arg(&lib)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&program)
            .output()
            .expect("cc runs");
        assert!(
            build.status.success(),
            "example {n} does not build:\n{code}\n{}",
            String::from_utf8_lossy(&build.stderr)
        );
        let run = Command::new(&program).output().expect("example runs");
        assert!(run.status.success(), "example {n} fails:\n{code}");
        let got = String::from_utf8_lossy(&run.stdout);
        let got: Vec<&str> = got.lines().map(str::trim_end).collect();
        let want: Vec<&str> = expected.lines().map(str::trim_end).collect();
        assert_eq!(
            got, want,
            "example {n} prints other text than the page:\n{code}"
        );
    }
}

#[test]
fn the_page_has_its_sections_in_order_and_a_full_section_for_each_function() {
    // Given the C page, when its headings are read, then the sections come in order and each function has all its parts.
    let mut at = 0;
    for s in SECTIONS {
        let found = PAGE
            .lines()
            .skip(at)
            .position(|l| l == s)
            .unwrap_or_else(|| panic!("{s} is missing or out of order"));
        at += found + 1;
    }
    assert!(PAGE.lines().next() == Some("# ricemath-interp, for C"));
    assert!(
        PAGE.lines()
            .nth(2)
            .is_some_and(|l| l.starts_with("**Languages:** "))
    );
    let lines: Vec<&str> = PAGE.lines().collect();
    for f in FUNCTIONS {
        let start = lines
            .iter()
            .position(|l| *l == format!("### `{f}`"))
            .unwrap_or_else(|| panic!("no section for {f}"));
        let end = (start + 1..lines.len())
            .find(|&j| lines[j].starts_with('#'))
            .unwrap_or(lines.len());
        let mut from = start;
        for part in PARTS {
            let p = (from..end).find(|&j| lines[j].starts_with(part));
            assert!(p.is_some(), "{f}: part {part} is missing or out of order");
            from = p.unwrap() + 1;
        }
        assert!(PAGE.contains(&format!("](#{f})")), "no index link to {f}");
    }
}

#[test]
fn every_link_is_absolute_or_inside_the_page() {
    // Given the C page, when its links are read, then each is an https link or a # link.
    let mut fence = false;
    for (i, line) in PAGE.lines().enumerate() {
        if line.starts_with("```") {
            fence = !fence;
        }
        if fence {
            continue;
        }
        let mut rest = line;
        while let Some(p) = rest.find("](") {
            let tail = &rest[p + 2..];
            let end = tail.find(')').expect("link is closed");
            let link = &tail[..end];
            assert!(
                link.starts_with("https://") || link.starts_with('#'),
                "line {}: link {link}",
                i + 1
            );
            rest = &tail[end..];
        }
    }
}
