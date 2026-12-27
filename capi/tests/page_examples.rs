//! The C page `docs/c-api.md`: each ```c example is compiled against the C library and run, and its
//! output is compared with the ```text block that follows it. A block without `main` is wrapped in a
//! `main` function with `stdio.h` and the header. The page also keeps its parts in order.

#[cfg(all(
    unix,
    not(target_env = "musl"),
    not(target_arch = "arm"),
    not(target_arch = "x86"),
    not(target_arch = "s390x"),
    not(target_arch = "riscv64"),
    not(target_arch = "powerpc64")
))]
mod tool_present;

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

/// Read a fenced block and reject a missing closing fence.
fn block<'a>(lines: &mut impl Iterator<Item = &'a str>) -> Result<String, &'static str> {
    let mut contents = Vec::new();
    for line in lines.by_ref() {
        if line.starts_with("```") {
            return Ok(contents.join("\n"));
        }
        contents.push(line);
    }
    Err("code block is not closed")
}

/// Pairs of (C source, expected output) from the page, in order.
fn examples() -> Result<Vec<(String, String)>, &'static str> {
    let mut lines = PAGE.lines();
    let mut pairs = Vec::new();
    while let Some(line) = lines.next() {
        if line != "```c" {
            continue;
        }
        let code = block(&mut lines)?;
        if lines.find(|line| !line.is_empty()) != Some("```text") {
            return Err("a C block has no output block");
        }
        pairs.push((code, block(&mut lines)?));
    }
    Ok(pairs)
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// The static library; builds it when the release build is missing.
fn library() -> std::io::Result<PathBuf> {
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or_else(
        || root().join("target"),
        |value| {
            let path = PathBuf::from(value);
            if path.is_absolute() {
                path
            } else {
                root().join(path)
            }
        },
    );
    let lib = target.join("release/libricemath_interp_capi.a");
    if !lib.exists() {
        let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
        let ok = Command::new(cargo)
            .args([
                "build",
                "--offline",
                "--locked",
                "-j",
                "2",
                "--release",
                "-p",
                "ricemath-interp-capi",
            ])
            .current_dir(root())
            .status()?
            .success();
        assert!(
            ok && lib.exists(),
            "the C library is missing: {}",
            lib.display()
        );
    }
    Ok(lib)
}

#[cfg(all(
    unix,
    not(target_env = "musl"),
    not(target_arch = "arm"),
    not(target_arch = "x86"),
    not(target_arch = "s390x"),
    not(target_arch = "riscv64"),
    not(target_arch = "powerpc64")
))]
#[test]
fn every_c_example_prints_the_output_on_the_page() -> Result<(), Box<dyn core::error::Error>> {
    // Given the C page, when each example is compiled and run, then its output equals the block after it.
    let lib = library()?;
    if !tool_present::tool_present("cc", "--version") {
        return Ok(());
    }
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("c-page-examples");
    fs::create_dir_all(&dir)?;
    let pairs = examples()?;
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
        fs::write(&file, source)?;
        let build = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
            .arg(root().join("capi/include"))
            .arg(&file)
            .arg(&lib)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&program)
            .output()?;
        assert!(
            build.status.success(),
            "example {n} does not build:\n{code}\n{}",
            String::from_utf8_lossy(&build.stderr)
        );
        let run = Command::new(&program).output()?;
        assert!(run.status.success(), "example {n} fails:\n{code}");
        let got = String::from_utf8_lossy(&run.stdout);
        let got: Vec<&str> = got.lines().map(str::trim_end).collect();
        let want: Vec<&str> = expected.lines().map(str::trim_end).collect();
        assert_eq!(
            got, want,
            "example {n} prints other text than the page:\n{code}"
        );
    }
    Ok(())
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
    assert_eq!(PAGE.lines().next(), Some("# ricemath-interp, for C"));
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
        let mut body = lines
            .iter()
            .skip(start + 1)
            .take_while(|l| !l.starts_with('#'));
        for part in PARTS {
            assert!(
                body.any(|l| l.starts_with(part)),
                "{f}: part {part} is missing or out of order"
            );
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
        while let Some((_, tail)) = rest.split_once("](") {
            let Some((link, remaining)) = tail.split_once(')') else {
                panic!("line {}: link is not closed", i + 1);
            };
            assert!(
                link.starts_with("https://") || link.starts_with('#'),
                "line {}: link {link}",
                i + 1
            );
            rest = remaining;
        }
    }
}
