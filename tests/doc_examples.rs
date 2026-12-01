//! Executable README examples and checks that the function index follows the root API.
mod common;

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::{Extrapolate, Linear};
    let time_s = [0.0_f64, 1.0, 2.0];
    let distance_m = [0.0, 2.0, 4.0];
    let line = Linear::new(&time_s, &distance_m, Extrapolate::Error)?;
    let [distance, speed] = line.eval(0.5)?;
    assert_eq!(distance, 1.0); // metres
    assert_eq!(speed, 2.0); // metres per second
    let area = line.integral(0.0, 2.0)?;
    assert_eq!(area, 4.0); // metre-seconds
    Ok(())
}

#[test]
fn readme_rust_blocks_match_executed_examples() {
    // Given the README, when Rust blocks are extracted, then each is an executed test body.
    let readme = include_str!("../README.md");
    let tests = include_str!("doc_examples.rs");
    let blocks: Vec<_> = readme.split("```rust\n").skip(1).collect();
    assert_eq!(blocks.len(), 1);
    for block in blocks {
        let body = block.split("```").next().unwrap();
        let indented: String = body.lines().map(|line| format!("    {line}\n")).collect();
        assert!(
            tests.contains(&indented),
            "README example differs from its test"
        );
    }
}

#[test]
fn readme_sections_and_root_function_index() {
    // Given root re-exports, when the README is read, then every free function has an index row.
    let readme = include_str!("../README.md");
    let headings = [
        "## What you can compute",
        "## Install and interpolate a value",
        "## Function index",
        "## Errors and input rules",
        "## Accuracy and validation",
        "## Other languages",
        "## Citations and licence",
    ];
    let mut rest = readme;
    for heading in headings {
        rest = rest
            .split_once(heading)
            .expect("missing or unordered section")
            .1;
    }
    for line in include_str!("../src/lib.rs").lines() {
        if let Some(export) = line.strip_prefix("pub use ") {
            let (_, items) = export.split_once("::").unwrap();
            for name in items.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
                if name.starts_with(|c: char| c.is_ascii_lowercase()) {
                    assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
                }
            }
        }
    }
}
