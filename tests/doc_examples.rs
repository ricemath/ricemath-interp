//! Executable README and guide examples, navigation, and root API index checks.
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
        let indented = body.lines().fold(String::new(), |mut text, line| {
            text.push_str("    ");
            text.push_str(line);
            text.push('\n');
            text
        });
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
        if let Some((_, rest)) = line.split_once("](docs/guide/") {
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
        assert!(
            !target.contains("://"),
            "expected repository link: {target}"
        );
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
