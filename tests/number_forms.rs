//! The exact input numbers through the public types, and the tool that writes the `_f32` and `_ratio` forms.

mod tool_present;

use ricemath_interp::{ExactNumber, Fraction};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[test]
fn an_integer_that_f64_cannot_hold_is_refused() {
    let limit = 9_007_199_254_740_992_i64; // 2^53
    assert_eq!(limit.to_f64(), Some(9_007_199_254_740_992.0));
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
    assert_eq!(u64::MAX.to_f64(), None);
    assert_eq!(i32::MIN.to_f64(), Some(-2_147_483_648.0));
    assert_eq!(7_u32.to_f64(), Some(7.0));
    assert_eq!(
        (1, 3).to_f64(),
        Fraction::new(1, 3).and_then(Fraction::to_float)
    );
    assert_eq!((1, 0).to_f64(), None);
}

#[test]
fn requested_uncertainty_forms_have_a_form_or_a_reason() {
    // Given the requested functions, when their inventory is read, then each has a form or a reason.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    // The inventory is repository documentation, outside the published package.
    if !root.join("tools").is_dir() {
        return;
    }
    let groups = [
        ("aaa", "aaa_eval"),
        (
            "bspline",
            "bspline_value bspline_derivative bspline_integral",
        ),
        (
            "rational",
            "barycentric_rational_eval barycentric_rational_derivative floater_hormann",
        ),
        ("scattered", "rbf_fit rbf_value"),
        ("smoothing", "smoothing_spline_lambda smoothing_spline_sse"),
        (
            "uncertain",
            "linear_u linear_u_cov linear_u_xq covariance_between_linear cubic_u cubic_u_cov \
             cubic_u_xq covariance_between_cubic pchip_u pchip_u_xq akima_u akima_u_xq",
        ),
    ];
    for (module, names) in groups {
        let text =
            fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv"))).unwrap();
        for name in names.split_whitespace() {
            let rows: Vec<_> = text
                .lines()
                .filter(|line| line.split('\t').next() == Some(name))
                .collect();
            assert_eq!(
                rows.len(),
                1,
                "{module}::{name}: expected one inventory row"
            );
            let cells: Vec<_> = rows.first().unwrap().split('\t').collect();
            assert_eq!(cells.len(), 9, "{module}::{name}: invalid inventory row");
            let form = cells.get(3).unwrap();
            if *form == "-" {
                let reason = cells
                    .last()
                    .unwrap()
                    .split(';')
                    .map(str::trim)
                    .find_map(|part| part.strip_prefix("uncertain: "))
                    .unwrap_or_default();
                assert!(
                    !reason.is_empty() && !reason.contains("to do") && !reason.contains('?'),
                    "{module}::{name}: missing uncertainty form or reason"
                );
            } else {
                assert!(
                    !form.is_empty() && *form != "?",
                    "{module}::{name}: unresolved uncertainty form"
                );
            }
        }
    }
}

fn tool(root: &Path, args: &[&str]) -> (bool, String) {
    let path = root.join("tools/gen_number_forms.py");
    let run = Command::new("python3")
        .arg("-I")
        .arg(path)
        .args(args)
        .output()
        .unwrap();
    let text = [run.stdout, run.stderr].concat();
    (run.status.success(), String::from_utf8(text).unwrap())
}

#[test]
fn the_check_finds_a_new_function_and_an_open_cell() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !here.join("tools").is_dir() || !tool_present::tool_present("python3", "--version") {
        return;
    }
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("number-forms");
    let _ = fs::remove_dir_all(&root);
    for folder in ["src", "tools"] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    let script = "tools/gen_number_forms.py";
    fs::copy(here.join(script), root.join(script)).unwrap();
    let source = root.join("src/a.rs");
    let one =
        "/// `half(1.0)`\npub fn half(x: f64) -> Result<f64, Error> {}\n\npub fn half_u() {}\n";
    fs::write(&source, one).unwrap();
    assert!(tool(&root, &["--write", "a"]).0);
    assert_eq!(
        tool(&root, &["--check"]),
        (
            true,
            "number forms: ok, 1 modules; without a list: none\n".into()
        )
    );

    let text = fs::read_to_string(&source).unwrap();
    fs::write(
        &source,
        format!("{text}\npub fn twice(x: f64) -> f64 {{}}\n"),
    )
    .unwrap();
    let (ok, message) = tool(&root, &["--check"]);
    assert!(!ok && message.contains("a.tsv: is old"), "{message}");
    assert!(tool(&root, &["--write", "a"]).0);
    let (ok, message) = tool(&root, &["--check"]);
    assert!(
        !ok && message.contains("twice: replace the `?`"),
        "{message}"
    );
    fs::remove_dir_all(&root).unwrap();
}
