//! Equation checks for the spline derivations and their bibliography entries.
mod common;

#[test]
fn given_spline_register_when_read_then_derivations_are_complete() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = root.join("docs/bibliography/functions.toml");
    // The published crate omits the repository bibliography.
    if !path.exists() {
        return;
    }
    let register = std::fs::read_to_string(path).unwrap();
    for (module, names) in [
        ("bspline", &[
            "bspline_basis", "bspline_value", "bspline_basis_derivs", "bspline_derivative",
            "bspline_integral", "bspline_insert_knot", "bspline_interpolate_knots",
            "bspline_interpolate", "bspline_interpolate_end", "bspline_least_squares",
        ][..]),
        ("periodic", &["periodic_spline_slopes"][..]),
        ("bicubic", &["bicubic", "bicubic_slopes"][..]),
        ("ndgrid", &["tricubic", "tricubic_slopes"][..]),
    ] {
        let method = std::fs::read_to_string(root.join(format!("docs/methods/{module}.md"))).unwrap();
        for name in names {
            let entry = register.split(&format!("[\"{name}\"]")).nth(1).unwrap()
                .split("\n[").next().unwrap();
            assert!(entry.contains("kind = \"derived\""), "{name}");
            let section = method.split(&format!("## {name}\n")).nth(1).unwrap()
                .split("\n## ").next().unwrap();
            assert!(section.contains("Derivation:"), "{name}");
        }
    }
}
