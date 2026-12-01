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

#[test]
fn guide_pages_have_sections_and_executed_rust_blocks() {
    // Given each guide, when its sections and Rust blocks are checked, then the example is an executed test body.
    let pages = [
        "interpolate-values-derivatives-and-integrals",
        "fit-cubic-splines-with-end-conditions",
        "interpolate-monotone-data-with-pchip",
        "interpolate-with-akima-and-makima",
        "evaluate-interpolation-at-sorted-points",
    ];
    let tests = include_str!("doc_examples.rs");
    for page in pages {
        let path = format!("{}/docs/guide/{page}.md", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(path).expect("guide must exist");
        assert!(text.lines().count() <= 70, "{page} is too long");
        for heading in [
            "## Compute",
            "## Inputs",
            "## Handle errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(text.contains(heading), "{page}: missing {heading}");
        }
        let blocks: Vec<_> = text.split("```rust\n").skip(1).collect();
        assert_eq!(blocks.len(), 1, "{page}: one complete example");
        for (index, block) in blocks.iter().enumerate() {
            let body = block.split("```").next().unwrap();
            let indented: String = body.lines().map(|line| format!("    {line}\n")).collect();
            let name = format!("fn {}_block_{}()", page.replace('-', "_"), index + 1);
            let executed = tests.split_once(&name).expect("named example test").1;
            assert!(executed.starts_with(&format!(
                " -> Result<(), ricemath_interp::Error> {{\n{indented}}}"
            )));
        }
    }
}

#[test]
fn interpolate_values_derivatives_and_integrals_block_1() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::{Extrapolate, Linear, PiecewiseCubic};
    let time_s = [0.0_f64, 1.0, 2.0];
    let distance_m = [0.0, 1.0, 8.0];
    let speed_m_s = [0.0, 3.0, 12.0];
    let curve = PiecewiseCubic::new(&time_s, &distance_m, &speed_m_s, Extrapolate::Error)?;
    let [distance, speed, acceleration] = curve.eval(1.5)?;
    let area = curve.integral(0.0, 2.0)?;
    println!("{distance} m, {speed} m/s, {acceleration} m/s²; integral {area} m·s");
    assert_eq!(
        [distance, speed, acceleration, area],
        [3.375, 6.75, 9.0, 4.0]
    );
    let line = Linear::new(&time_s, &distance_m, Extrapolate::Error)?;
    println!("linear [m, m/s]: {:?}", line.eval(1.5)?);
    assert_eq!(line.eval(1.5)?, [4.5, 7.0]);
    Ok(())
}

#[test]
fn fit_cubic_splines_with_end_conditions_block_1() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::{EndCondition, Extrapolate, PiecewiseCubic, cubic_spline_slopes};
    let time_s = [0.0_f64, 1.0, 2.0];
    let distance_m = [0.0, 1.0, 8.0];
    let end = EndCondition::Clamped {
        left: 0.0,
        right: 12.0,
    }; // m/s
    let (mut work, mut slopes) = ([0.0; 3], [0.0; 3]);
    cubic_spline_slopes(&time_s, &distance_m, end, &mut work, &mut slopes)?;
    let curve = PiecewiseCubic::new(&time_s, &distance_m, &slopes, Extrapolate::Error)?;
    let distance = curve.value(1.5)?;
    println!("distance at 1.5 s: {distance} m");
    assert!((distance - 3.375).abs() < 1e-12);
    Ok(())
}

#[test]
fn interpolate_monotone_data_with_pchip_block_1() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::{Extrapolate, PiecewiseCubic, pchip_slopes};
    let time_s = [0.0_f64, 1.0, 2.0, 3.0];
    let distance_m = [0.0, 1.0, 1.0, 2.0];
    let mut slopes = [0.0; 4]; // m/s
    pchip_slopes(&time_s, &distance_m, &mut slopes)?;
    let curve = PiecewiseCubic::new(&time_s, &distance_m, &slopes, Extrapolate::Error)?;
    let distance = curve.value(1.5)?;
    println!("distance at 1.5 s: {distance} m");
    assert_eq!(distance, 1.0);
    assert_eq!([slopes[1], slopes[2]], [0.0, 0.0]);
    Ok(())
}

#[test]
fn interpolate_with_akima_and_makima_block_1() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::{Extrapolate, PiecewiseCubic, akima_slopes, makima_slopes};
    let time_s = [0.0_f64, 1.0, 2.0];
    let distance_m = [-1.0, 2.0, 5.0];
    let (mut akima, mut makima) = ([0.0; 3], [0.0; 3]); // m/s
    akima_slopes(&time_s, &distance_m, &mut akima)?;
    makima_slopes(&time_s, &distance_m, &mut makima)?;
    for (name, slopes) in [("Akima", &akima), ("makima", &makima)] {
        let curve = PiecewiseCubic::new(&time_s, &distance_m, slopes, Extrapolate::Error)?;
        let distance = curve.value(0.5)?;
        println!("{name} distance at 0.5 s: {distance} m");
        assert_eq!(distance, 0.5);
    }
    Ok(())
}

#[test]
fn evaluate_interpolation_at_sorted_points_block_1() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::{
        Extrapolate, Linear, PiecewiseCubic, cubic_values_sorted, linear_values_sorted,
    };
    let time_s = [0.0_f64, 1.0];
    let distance_m = [0.0, 1.0];
    let speed_m_s = [1.0, 1.0];
    let line = Linear::new(&time_s, &distance_m, Extrapolate::Error)?;
    let curve = PiecewiseCubic::new(&time_s, &distance_m, &speed_m_s, Extrapolate::Error)?;
    let queries_s = [0.0, 0.5, 0.5, 1.0];
    let (mut linear_m, mut cubic_m) = ([0.0; 4], [0.0; 4]);
    linear_values_sorted(&line, &queries_s, &mut linear_m)?;
    cubic_values_sorted(&curve, &queries_s, &mut cubic_m)?;
    println!("linear distances [m]: {linear_m:?}; cubic distances [m]: {cubic_m:?}");
    assert_eq!(linear_m, queries_s);
    assert_eq!(cubic_m, queries_s);
    Ok(())
}
