//! Executable README and guide examples, navigation, and root API index checks.
mod common;

// BEGIN README EXAMPLES: copies of the README examples. The test runs each one and compares what it prints.
use core::cell::RefCell;

thread_local! {
    static OUT: RefCell<String> = const { RefCell::new(String::new()) };
}

// Replaces `println!` in the README examples: the text goes to `OUT`.
macro_rules! println {
    ($($arg:tt)*) => {{
        let text = format!($($arg)*);
        crate::OUT.with(|out| {
            let mut out = out.borrow_mut();
            out.push_str(&text);
            out.push('\n');
        });
    }};
}

mod program_0 {
    use ricemath_interp::{Extrapolate, Linear};

    fn main() -> Result<(), ricemath_interp::Error> {
        let time_s = [0.0_f64, 1.0, 2.0];
        let distance_m = [0.0, 2.0, 4.0];
        let line = Linear::new(&time_s, &distance_m, Extrapolate::Error)?;
        let [distance, speed] = line.eval(0.5)?;
        println!("distance: {distance} m, speed: {speed} m/s");
        let area = line.integral(0.0, 2.0)?;
        println!("area: {area} m s");
        Ok(())
    }

    pub(crate) fn run() -> Result<(), ricemath_interp::Error> {
        main()
    }
}

mod program_1 {
    use ricemath_interp::{Extrapolate, Linear};

    fn main() {
        let time_s = [0.0_f64, 1.0, 2.0];
        let distance_m = [0.0, 2.0, 4.0];
        let line = Linear::new(&time_s, &distance_m, Extrapolate::Error).expect("good data");
        match line.value(3.0) {
            Ok(distance) => println!("distance: {distance} m"),
            Err(error) => println!("error: {error}"),
        }
    }

    pub(crate) fn run() {
        main();
    }
}

fn example_2() {
    use ricemath_interp::check_grid;
    let x = [0.0_f64, 1.0, 1.0];
    match check_grid("x", &x, 2) {
        Ok(()) => println!("the grid is good"),
        Err(error) => println!("{error}"),
    }
}

fn example_3() {
    use ricemath_interp::check_values;
    let y = [1.0_f64, 2.0, f64::NAN];
    match check_values("y", &y, 3) {
        Ok(()) => println!("the values are good"),
        Err(error) => println!("{error}"),
    }
}

fn example_4() {
    use ricemath_interp::find_interval;
    let x = [0.0_f64, 1.0, 2.0, 4.0];
    println!("{}", find_interval(&x, 2.5));
    println!("{}", find_interval(&x, 1.0));
}

fn example_5() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::{Extrapolate, Linear};
    let x = [0.0_f64, 1.0, 2.0];
    let y = [0.0, 2.0, 3.0];
    let line = Linear::new(&x, &y, Extrapolate::Error)?;
    println!("{:?}", line.knots());
    println!("{:?}", line.values());
    Ok(())
}

fn example_6() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::{Extrapolate, Linear};
    let x = [0.0_f64, 1.0, 2.0];
    let y = [0.0, 2.0, 3.0];
    let line = Linear::new(&x, &y, Extrapolate::Error)?;
    println!("{:?}", line.eval(1.5)?);
    Ok(())
}

fn example_7() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::{Extrapolate, Linear};
    let x = [0.0_f64, 1.0, 2.0];
    let y = [0.0, 2.0, 3.0];
    let line = Linear::new(&x, &y, Extrapolate::Error)?;
    println!("{}", line.value(1.5)?);
    Ok(())
}

fn example_8() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::{Extrapolate, Linear};
    let x = [0.0_f64, 1.0, 2.0];
    let y = [0.0, 2.0, 3.0];
    let line = Linear::new(&x, &y, Extrapolate::Error)?;
    println!("{}", line.derivative(0.5)?);
    Ok(())
}

fn example_9() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::{Extrapolate, Linear};
    let x = [0.0_f64, 1.0, 2.0];
    let y = [0.0, 2.0, 3.0];
    let line = Linear::new(&x, &y, Extrapolate::Error)?;
    println!("{}", line.integral(0.0, 2.0)?);
    Ok(())
}

fn example_10() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::{Extrapolate, PiecewiseCubic};
    let x = [0.0_f64, 1.0, 2.0];
    let y = [0.0, 1.0, 4.0];
    let d = [0.0, 2.0, 4.0];
    let curve = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error)?;
    println!("{:?}", curve.slopes());
    Ok(())
}

fn example_11() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::{Extrapolate, PiecewiseCubic};
    let x = [0.0_f64, 1.0, 2.0];
    let y = [0.0, 1.0, 4.0];
    let d = [0.0, 2.0, 4.0];
    let curve = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error)?;
    println!("{:?}", curve.eval(1.5)?);
    Ok(())
}

fn example_12() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::{Extrapolate, PiecewiseCubic};
    let x = [0.0_f64, 1.0, 2.0];
    let y = [0.0, 1.0, 4.0];
    let d = [0.0, 2.0, 4.0];
    let curve = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error)?;
    println!("{}", curve.value(1.5)?);
    Ok(())
}

fn example_13() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::{Extrapolate, PiecewiseCubic};
    let x = [0.0_f64, 1.0, 2.0];
    let y = [0.0, 1.0, 4.0];
    let d = [0.0, 2.0, 4.0];
    let curve = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error)?;
    println!("{}", curve.derivative(1.5)?);
    Ok(())
}

fn example_14() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::{Extrapolate, PiecewiseCubic};
    let x = [0.0_f64, 1.0, 2.0];
    let y = [0.0, 1.0, 4.0];
    let d = [0.0, 2.0, 4.0];
    let curve = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error)?;
    println!("{}", curve.second_derivative(1.5)?);
    Ok(())
}

fn example_15() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::{Extrapolate, PiecewiseCubic};
    let x = [0.0_f64, 1.0, 2.0];
    let y = [0.0, 1.0, 4.0];
    let d = [0.0, 2.0, 4.0];
    let curve = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error)?;
    println!("{}", curve.integral(0.0, 2.0)?);
    Ok(())
}

fn example_16() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::{EndCondition, cubic_spline_slopes};
    let x = [0.0_f64, 1.0, 2.0, 3.0];
    let y = [0.0, 1.0, 8.0, 27.0];
    let mut work = [0.0; 4];
    let mut d = [0.0; 4];
    cubic_spline_slopes(&x, &y, EndCondition::NotAKnot, &mut work, &mut d)?;
    println!("{:?}", d);
    Ok(())
}

fn example_17() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::periodic_spline_slopes;
    let x = [0.0_f64, 1.0, 2.0, 3.0, 4.0];
    let y = [0.0, 1.0, 0.0, -1.0, 0.0];
    let mut work = [0.0; 10];
    let mut d = [0.0; 5];
    periodic_spline_slopes(&x, &y, &mut work, &mut d)?;
    println!("{:?}", d);
    Ok(())
}

fn example_18() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::pchip_slopes;
    let x = [0.0_f64, 1.0, 2.0, 3.0];
    let y = [0.0, 1.0, 1.5, 1.6];
    let mut d = [0.0; 4];
    pchip_slopes(&x, &y, &mut d)?;
    println!("{:?}", d);
    Ok(())
}

fn example_19() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::akima_slopes;
    let x = [0.0_f64, 1.0, 2.0, 3.0, 4.0];
    let y = [0.0, 1.0, 2.0, 2.0, 2.5];
    let mut d = [0.0; 5];
    akima_slopes(&x, &y, &mut d)?;
    println!("{:?}", d);
    Ok(())
}

fn example_20() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::makima_slopes;
    let x = [0.0_f64, 1.0, 2.0, 3.0, 4.0];
    let y = [0.0, 1.0, 2.0, 2.0, 2.5];
    let mut d = [0.0; 5];
    makima_slopes(&x, &y, &mut d)?;
    println!("{:?}", d);
    Ok(())
}

fn example_21() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::{Extrapolate, Linear, linear_values_sorted};
    let x = [0.0_f64, 1.0, 2.0];
    let y = [0.0, 2.0, 3.0];
    let line = Linear::new(&x, &y, Extrapolate::Error)?;
    let t = [0.0, 0.5, 1.5];
    let mut out = [0.0; 3];
    linear_values_sorted(&line, &t, &mut out)?;
    println!("{:?}", out);
    Ok(())
}

fn example_22() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::{Extrapolate, PiecewiseCubic, cubic_values_sorted, pchip_slopes};
    let x = [0.0_f64, 1.0, 2.0, 3.0];
    let y = [0.0, 1.0, 1.5, 1.6];
    let mut d = [0.0; 4];
    pchip_slopes(&x, &y, &mut d)?;
    let curve = PiecewiseCubic::new(&x, &y, &d, Extrapolate::Error)?;
    let t = [0.5, 1.5, 2.5];
    let mut out = [0.0; 3];
    cubic_values_sorted(&curve, &t, &mut out)?;
    println!("{:?}", out);
    Ok(())
}

fn example_23() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::{Extrapolate, bilinear};
    let x = [0.0_f64, 1.0];
    let y = [0.0, 1.0, 2.0];
    let z = [0.0, 1.0, 2.0, 1.0, 2.0, 3.0];
    let r = bilinear(&x, &y, &z, [0.5, 0.5], Extrapolate::Error)?;
    println!("{:?}", r);
    Ok(())
}

fn example_24() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::bicubic_slopes;
    let x = [0.0_f64, 1.0, 2.0];
    let y = [0.0, 1.0, 2.0];
    let z = [0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 0.0, 2.0, 4.0];
    let mut work = [0.0; 9];
    let mut slopes = [0.0; 27];
    bicubic_slopes(&x, &y, &z, &mut work, &mut slopes)?;
    println!("{:?}", &slopes[..9]);
    Ok(())
}

fn example_25() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::{Extrapolate, bicubic, bicubic_slopes};
    let x = [0.0_f64, 1.0, 2.0];
    let y = [0.0, 1.0, 2.0];
    let z = [0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 0.0, 2.0, 4.0];
    let mut work = [0.0; 9];
    let mut slopes = [0.0; 27];
    bicubic_slopes(&x, &y, &z, &mut work, &mut slopes)?;
    let r = bicubic(&x, &y, &z, &slopes, [0.5, 1.5], Extrapolate::Error)?;
    println!("{:?}", r);
    Ok(())
}

const EXAMPLES: [fn() -> Result<(), ricemath_interp::Error>; 26] = [
    program_0::run,
    || {
        program_1::run();
        Ok(())
    },
    || {
        example_2();
        Ok(())
    },
    || {
        example_3();
        Ok(())
    },
    || {
        example_4();
        Ok(())
    },
    example_5,
    example_6,
    example_7,
    example_8,
    example_9,
    example_10,
    example_11,
    example_12,
    example_13,
    example_14,
    example_15,
    example_16,
    example_17,
    example_18,
    example_19,
    example_20,
    example_21,
    example_22,
    example_23,
    example_24,
    example_25,
];

// END README EXAMPLES

/// Removes all white space and trailing commas, so that the layout of a block does not matter.
fn squash(text: &str) -> String {
    let text: String = text.split_whitespace().collect();
    text.replace(",}", "}")
        .replace(",)", ")")
        .replace(",]", "]")
}

/// Returns each Rust block of the README with the text block that follows it.
fn readme_examples(readme: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for chunk in readme.split("```rust\n").skip(1) {
        let (code, rest) = chunk.split_once("\n```").expect("closed Rust block");
        if let Some(output) = rest.trim_start().strip_prefix("```text\n") {
            let (output, _) = output.split_once("\n```").expect("closed text block");
            found.push((code.to_string(), output.to_string()));
        }
    }
    found
}

#[test]
fn readme_examples_run_and_print_the_shown_result() {
    // Given the README examples, when each tested copy runs, then its output equals the text block after it.
    let readme = include_str!("../README.md");
    let tests = squash(include_str!("doc_examples.rs"));
    let examples = readme_examples(readme);
    assert_eq!(examples.len(), EXAMPLES.len());
    let mut printed = Vec::new();
    for (index, (code, _)) in examples.iter().enumerate() {
        assert!(
            tests.contains(&squash(code)),
            "README example {index} differs from its test"
        );
        OUT.with(|out| out.borrow_mut().clear());
        EXAMPLES[index]().expect("the example runs");
        let got = OUT.with(|out| out.borrow().clone());
        printed.push(got.trim_end().to_string());
    }
    // The printed text goes to the build folder, so that a writer can copy it into the README.
    let target = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    if target.is_dir() {
        std::fs::write(
            target.join("readme_examples_out.txt"),
            printed.join("\n=====\n"),
        )
        .unwrap();
    }
    for (index, (_, shown)) in examples.iter().enumerate() {
        assert_eq!(printed[index], shown.trim_end(), "example {index}");
    }
}

#[test]
fn readme_tables_are_narrow_and_rust_lines_are_short() {
    // Given the README, when its tables and Rust blocks are measured, then they fit the crates.io column.
    let mut fence = None;
    for line in include_str!("../README.md").lines() {
        if let Some(language) = line.strip_prefix("```") {
            fence = match fence {
                Some(_) => None,
                None => Some(language),
            };
        } else if fence == Some("rust") {
            assert!(line.chars().count() <= 72, "long Rust line: {line}");
        } else if fence.is_none() && line.starts_with('|') {
            assert!(line.matches('|').count() <= 4, "wide table row: {line}");
        }
    }
}

/// Names supplied by the number-form generator, whose documentation follows the plain function.
fn generated_number_forms() -> std::collections::BTreeSet<String> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/generated");
    let mut names = std::collections::BTreeSet::new();
    if !dir.is_dir() {
        return names;
    }
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "rs") {
            for line in std::fs::read_to_string(path).unwrap().lines() {
                if let Some(tail) = line.strip_prefix("pub fn ") {
                    names.insert(tail.split('(').next().unwrap().to_owned());
                }
            }
        }
    }
    names
}

#[test]
fn readme_sections_and_root_function_index() {
    // Given root re-exports, when the README is read, then every free function has a linked index row.
    let readme = include_str!("../README.md");
    let headings = [
        "\n## Install",
        "\n## Quick start",
        "\n## Functions",
        "\n## Errors",
        "\n## Number types",
        "\n## Accuracy",
        "\n## Sources",
        "\n## Release notes",
        "\n## Help",
    ];
    let mut rest = readme;
    for heading in headings {
        rest = rest
            .split_once(heading)
            .expect("missing or unordered section")
            .1;
    }
    let generated = generated_number_forms();
    for line in include_str!("../src/lib.rs").lines() {
        if let Some(export) = line.strip_prefix("pub use ") {
            let (_, items) = export.split_once("::").unwrap();
            for name in items.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
                // Generated forms follow the README section of the plain function.
                if name.starts_with(|c: char| c.is_ascii_lowercase()) && !generated.contains(name) {
                    assert!(
                        readme.contains(&format!("\n- [`{name}`](#{name}): returns ")),
                        "missing {name}"
                    );
                    assert!(
                        readme.contains(&format!("\n### `{name}`\n")),
                        "no section for {name}"
                    );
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
        "interpolate-a-rectilinear-grid",
    ];
    let tests = include_str!("doc_examples.rs");
    for page in pages {
        let path = format!("{}/docs/guide/{page}.md", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(path).expect("guide must exist");
        assert!(text.lines().count() <= 70, "{page} is too long");
        for heading in "Compute|Inputs|Handle errors|Accuracy|Pitfalls|Related".split('|') {
            assert!(
                text.contains(&format!("## {heading}")),
                "{page}: missing {heading}"
            );
        }
        let (_, block) = text.split_once("```rust\n").expect("one Rust example");
        let (body, rest) = block.split_once("```").expect("closed Rust block");
        assert!(!rest.contains("```rust"), "{page}: one example per page");
        let indented = body.lines().fold(String::new(), |mut text, line| {
            text.push_str("    ");
            text.push_str(line);
            text.push('\n');
            text
        });
        let name = format!("fn {}_block_1()", page.replace('-', "_"));
        let executed = tests.split_once(&name).expect("named example test").1;
        assert!(executed.starts_with(&format!(
            " -> Result<(), ricemath_interp::Error> {{\n{indented}}}"
        )));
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

#[test]
fn guide_index_covers_readme_tasks_and_questions() {
    // Given README task links, when the index is read, then every task has a page and question map.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).expect("guide index");
    let (_, questions) = index
        .split_once("## Which function do I need?")
        .expect("question map");
    for line in include_str!("../README.md").lines() {
        if let Some((_, rest)) =
            line.split_once("](https://github.com/ricemath/ricemath-interp/blob/main/docs/guide/")
        {
            let (page, _) = rest.split_once(')').unwrap();
            assert!(
                root.join("docs/guide").join(page).is_file(),
                "missing {page}"
            );
            if page != "index.md" {
                assert!(index.contains(&format!("]({page})")), "unlisted {page}");
                assert!(questions.contains(&format!("]({page})")), "unmapped {page}");
            }
        }
    }
    for synonym in [
        "Hermite", "PCHIP", "Fritsch", "makima", "periodic", "batch", "bilinear", "bicubic",
    ] {
        assert!(questions.contains(synonym), "missing synonym {synonym}");
    }
}

fn check_local_markdown_links(root: &std::path::Path, document: &std::path::Path) {
    let text = std::fs::read_to_string(document).unwrap();
    for rest in text.split("](").skip(1) {
        let (target, _) = rest.split_once(')').expect("closed link");
        let base = "https://github.com/ricemath/ricemath-interp/blob/main/";
        if let Some(local) = target.strip_prefix(base) {
            let local = local.split('#').next().unwrap();
            assert!(root.join(local).exists(), "broken link {target}");
            continue;
        }
        if target.starts_with("https://") || target.starts_with('#') {
            continue;
        }
        let path = target.split('#').next().unwrap();
        let resolved = document
            .parent()
            .unwrap()
            .join(path)
            .canonicalize()
            .unwrap_or_else(|_| panic!("{}: broken link {target}", document.display()));
        assert!(
            resolved.starts_with(root),
            "link leaves repository: {target}"
        );
    }
}

#[test]
fn readme_and_guide_links_resolve_inside_repository() {
    // Given README and every guide, when local links resolve, then their targets exist in this repository.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .canonicalize()
        .unwrap();
    check_local_markdown_links(&root, &root.join("README.md"));
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|extension| extension == "md") {
            check_local_markdown_links(&root, &path);
        }
    }
}

#[test]
fn interpolate_a_rectilinear_grid_block_1() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::{Extrapolate, bicubic, bicubic_slopes, bilinear};
    let x_m = [0.0_f64, 1.0];
    let y_m = [0.0, 2.0];
    let temperature_k = [2.0, 8.0, 1.0, 7.0]; // z = 2 - x + 3*y
    let point_m = [0.5, 1.0];
    let linear = bilinear(&x_m, &y_m, &temperature_k, point_m, Extrapolate::Error)?;
    let (mut work, mut slopes) = ([0.0; 6], [0.0; 12]);
    bicubic_slopes(&x_m, &y_m, &temperature_k, &mut work, &mut slopes)?;
    let cubic = bicubic(
        &x_m,
        &y_m,
        &temperature_k,
        &slopes,
        point_m,
        Extrapolate::Error,
    )?;
    println!("bilinear [K, K/m, K/m]: {linear:?}; bicubic: {cubic:?}");
    assert_eq!(linear, [4.5, -1.0, 3.0]);
    assert_eq!(cubic, linear);
    Ok(())
}

// Given the shared replay routes, when run here, then oracle and scale checks pass.
#[test]
fn complementary_fixture_routes() {
    let report = common::replay_slopes::<f64, _>("pchip", |c| {
        let mut d = vec![0.0; c.x.len()];
        ricemath_interp::pchip::pchip_slopes(&c.x, &c.y, &mut d)?;
        Ok(d)
    });
    assert!(report.rows > report.error_rows && report.max_ratio <= 1.0);
    let report = common::replay_points::<f64, _>("hermite", |c| {
        ricemath_interp::PiecewiseCubic::new(&c.x, &c.y, &c.extra, c.ext)?.eval(c.t)
    });
    assert!(report.rows > report.error_rows && report.max_ratio <= 1.0);
    let report = common::replay_integrals::<f64, _>("hermite", |c| {
        ricemath_interp::PiecewiseCubic::new(&c.x, &c.y, &c.extra, c.ext)?.integral(c.a, c.b)
    });
    assert!(report.rows > report.error_rows && report.max_ratio <= 1.0);
    let report = common::replay_grid2d::<f64, _>("bilinear", |c| {
        ricemath_interp::bilinear::bilinear(&c.x, &c.y, &c.z, c.p, c.ext)
    });
    assert!(report.rows > report.error_rows && report.max_ratio <= 1.0);
}

#[test]
fn worked_examples_run_and_match_the_page() -> Result<(), ricemath_interp::Error> {
    use ricemath_interp::{Extrapolate, Linear, PiecewiseCubic, bilinear, pchip_slopes};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let page =
        std::fs::read_to_string(root.join("docs/pages/examples.md")).expect("worked examples page");
    let time_s = [0.0_f64, 1.0, 2.0];
    let distance_m = [0.0, 2.0, 4.0];
    let line = Linear::new(&time_s, &distance_m, Extrapolate::Error)?;
    let [distance, speed] = line.eval(0.5)?;
    assert_eq!(format!("{distance} m, {speed} m/s"), "1 m, 2 m/s");
    let x = [0.0_f64, 1.0, 2.0, 3.0];
    let y = [0.0, 1.0, 1.0, 2.0];
    let mut slopes = [0.0; 4];
    pchip_slopes(&x, &y, &mut slopes)?;
    let curve = PiecewiseCubic::new(&x, &y, &slopes, Extrapolate::Error)?;
    assert_eq!(format!("{} m", curve.value(1.5)?), "1 m");
    let gx = [0.0_f64, 1.0];
    let gy = [0.0, 1.0, 2.0];
    let gz = [0.0, 1.0, 2.0, 1.0, 2.0, 3.0];
    let surface = bilinear(&gx, &gy, &gz, [0.5, 0.5], Extrapolate::Error)?;
    assert_eq!(format!("{} m", surface[0]), "1 m");
    for shown in ["`(1.0, 2.0)`", "`1 m`", "`1 m`"] {
        assert!(
            page.contains(shown),
            "missing or changed printed result {shown}"
        );
    }
    assert_eq!(page.matches("Printed result:").count(), 3);
    for marker in ["linear_eval(", "pchip_slopes(", "bilinear("] {
        assert!(
            page.contains(marker),
            "missing Python example call {marker}"
        );
    }
    Ok(())
}
