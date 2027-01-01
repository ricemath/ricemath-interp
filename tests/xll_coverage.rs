//! Coverage test of the Excel XLL folder: each double-precision function of the C header
//! `capi/include/ricemath_interp.h` has a row `UDF(<name>, ...)` in `excel-xll/src/udf_list.h`, or a reason
//! in the list of exceptions below. The test fails and names the function that is not there.

use std::fs;

/// C names that the Excel XLL does not offer as worksheet functions, each with its reason.
const EXCEPTIONS: &[(&str, &str)] = &[
    (
        "status_name",
        "Excel shows every error as #NUM! or #VALUE!; no text of a status is returned",
    ),
    (
        "version",
        "the add-in manager shows the title; the library version is not a worksheet function",
    ),
    (
        "error_kind",
        "the XLL turns the error kind into #NUM! or #VALUE! inside each function",
    ),
    (
        "error_kind_name",
        "the XLL turns the error kind into #NUM! or #VALUE! inside each function",
    ),
    (
        "aaa_work_len",
        "the XLL makes the work space itself; the caller needs no length",
    ),
    (
        "bspline_work_len",
        "the XLL makes the work space itself; the caller needs no length",
    ),
    (
        "smoothing_spline_work_len",
        "the XLL makes the work space itself; the caller needs no length",
    ),
    (
        "tricubic_slopes_len",
        "the XLL makes the slope array itself; TRICUBIC_SLOPES returns it whole",
    ),
    (
        "rbf_tail_len",
        "the XLL sizes the coefficient array itself; RBF_FIT returns it whole",
    ),
    (
        "rbf_coef_len",
        "the XLL sizes the coefficient array itself; RBF_FIT returns it whole",
    ),
    (
        "rbf_work_len",
        "the XLL makes the work space itself; the caller needs no length",
    ),
];

fn root() -> String {
    env!("CARGO_MANIFEST_DIR").to_string()
}

/// The double-precision function names (without the prefix) declared in the header.
fn header_names(header: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in header.lines() {
        let Some(pos) = line.find("rm_interp_") else {
            continue;
        };
        if line.trim_start().starts_with("/*") || line.trim_start().starts_with('*') {
            continue;
        }
        let rest = &line[pos + "rm_interp_".len()..];
        let name: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if rest[name.len()..].starts_with('(') && !name.ends_with("_f32") && !names.contains(&name)
        {
            names.push(name);
        }
    }
    names
}

/// True when `source` has a row `UDF(<name>,` of the list of worksheet functions.
fn is_listed(source: &str, name: &str) -> bool {
    let row = format!("UDF({name},");
    source.lines().any(|l| l.starts_with(&row))
}

/// The names of the header that the Fortran source text does not offer and no exception covers.
fn missing(header: &str, source: &str) -> Vec<String> {
    header_names(header)
        .into_iter()
        .filter(|n| !EXCEPTIONS.iter().any(|(e, _)| e == n))
        // The number forms of this language come with their own task.
        .filter(|n| {
            !["_ratio", "_i64"].iter().any(|suffix| {
                n.strip_suffix(suffix)
                    .is_some_and(|base| is_listed(source, base))
            })
        })
        .filter(|n| !is_listed(source, n))
        .collect()
}

fn read_all() -> (String, String) {
    let header = fs::read_to_string(format!("{}/capi/include/ricemath_interp.h", root())).unwrap();
    let source = fs::read_to_string(format!("{}/excel-xll/src/udf_list.h", root())).unwrap();
    (header, source)
}

#[test]
fn given_the_header_when_the_xll_is_read_then_each_function_is_there() {
    let (header, source) = read_all();
    assert!(header_names(&header).len() > 60, "the header was not read");
    let m = missing(&header, &source);
    assert!(m.is_empty(), "functions that are not in excel-xll/: {m:?}");
}

#[test]
fn given_a_folder_without_one_function_when_the_test_runs_then_it_names_the_function() {
    let (header, source) = read_all();
    for name in [
        "rbf_fit",
        "aaa_eval",
        "derivative_at_u",
        "tricubic",
        "bspline_basis",
        "linear3",
    ] {
        let row = format!("UDF({name},");
        let broken: String = source
            .lines()
            .map(|l| {
                if l.starts_with(&row) {
                    "/* removed */"
                } else {
                    l
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        let m = missing(&header, &broken);
        assert!(m.contains(&name.to_string()), "{name} not named: {m:?}");
    }
}

#[test]
fn given_the_exceptions_when_listed_then_each_has_a_reason_and_is_in_the_header() {
    let (header, _) = read_all();
    let names = header_names(&header);
    for (n, why) in EXCEPTIONS {
        assert!(names.contains(&n.to_string()), "{n} is not in the header");
        assert!(
            why.len() > 20 && !why.contains("not written"),
            "{n}: weak reason"
        );
    }
}
