//! Runs the example of docs/guide/numbers-with-an-uncertainty.md and compares its output with the page.
mod common;

use ricemath_interp::{Extrapolate, Linear};

fn run() -> Result<String, ricemath_interp::Error> {
    let temperature_c = [0.0_f64, 10.0, 20.0];
    let resistance_ohm = [100.0, 103.9, 107.8];
    let std_dev_ohm = [0.1, 0.1, 0.1];
    let plain = Linear::new(&temperature_c, &resistance_ohm, Extrapolate::Error)?.value(15.0)?;
    let (value, std_dev) = ricemath_interp::uncertain::linear_u(
        &temperature_c,
        &resistance_ohm,
        &std_dev_ohm,
        15.0,
    )?;
    Ok(format!(
        "plain: {plain} ohm\nuncertain: {value} ohm, std_dev {std_dev} ohm\n"
    ))
}

#[test]
fn uncertainty_guide_example_prints_the_shown_output() {
    // Given the guide, when the example runs, then its output is the one on the page.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/guide").is_dir() {
        println!("docs/guide is not in this tree: guide check skipped");
        return;
    }
    let page = std::fs::read_to_string(root.join("docs/guide/numbers-with-an-uncertainty.md"))
        .expect("guide must exist");
    let (_, rest) = page.split_once("```rust\n").expect("Rust block");
    let (code, rest) = rest.split_once("```").expect("closed block");
    assert!(code.contains("linear_u(&temperature_c, &resistance_ohm, &std_dev_ohm, 15.0)"));
    let (_, shown) = rest.split_once("```text\n").expect("output block");
    let (shown, _) = shown.split_once("```").expect("closed output");
    assert_eq!(run().unwrap(), shown);
    // Given a reader, when the first sections are read, then std_dev is explained.
    assert!(page.contains("## Without uncertainty nothing changes"));
    assert!(page.contains("`std_dev` 0 is an exact number"));
}
