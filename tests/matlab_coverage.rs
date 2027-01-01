//! Coverage test of the MATLAB folder: each double-precision function of the C header
//! `capi/include/ricemath_interp.h` has a wrapper `matlab/generated/+ricemath/+interp/<name>.m`, or a
//! reason in the list of exceptions below. The test fails and names the function that is not there.

use std::fs;

/// C names that MATLAB does not offer as a function, each with its reason.
const EXCEPTIONS: &[(&str, &str)] = &[
    (
        "status_name",
        "decoding helper: the MATLAB error identifier and message carry the status name",
    ),
    (
        "error_kind",
        "decoding helper: the MATLAB error identifier ricemath:interp:<kind> carries the kind",
    ),
    (
        "error_kind_name",
        "decoding helper: the kind name is the last part of the MATLAB error identifier",
    ),
    (
        "aaa_work_len",
        "the gateway allocates the AAA work array; the caller needs no length",
    ),
    (
        "bspline_work_len",
        "the gateway allocates the B-spline work array; the caller needs no length",
    ),
    (
        "smoothing_spline_work_len",
        "the gateway allocates the smoothing work array; the caller needs no length",
    ),
    (
        "rbf_tail_len",
        "the gateway sizes the RBF buffers; the caller needs no length",
    ),
    (
        "rbf_coef_len",
        "the gateway sizes the RBF buffers; the caller needs no length",
    ),
    (
        "rbf_work_len",
        "the gateway sizes the RBF buffers; the caller needs no length",
    ),
    (
        "tricubic_slopes_len",
        "the gateway sizes the slopes; tricubic_slopes returns the full vector",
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

/// The names of the header that the wrapper list does not offer and no exception covers.
fn missing(header: &str, wrappers: &[String]) -> Vec<String> {
    header_names(header)
        .into_iter()
        .filter(|n| !EXCEPTIONS.iter().any(|(e, _)| e == n))
        // The number forms of this language come with their own task.
        .filter(|n| {
            !["_ratio", "_i64"].iter().any(|suffix| {
                n.strip_suffix(suffix)
                    .is_some_and(|base| wrappers.iter().any(|name| name == base))
            })
        })
        .filter(|n| !wrappers.contains(n))
        .collect()
}

fn read_all() -> (String, Vec<String>) {
    let header = fs::read_to_string(format!("{}/capi/include/ricemath_interp.h", root())).unwrap();
    let dir = format!("{}/matlab/generated/+ricemath/+interp", root());
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "m"))
        .map(|p| p.file_stem().unwrap().to_string_lossy().to_string())
        .collect();
    names.sort();
    (header, names)
}

#[test]
fn given_the_header_when_matlab_is_read_then_each_function_is_there() {
    let (header, names) = read_all();
    assert!(header_names(&header).len() > 60, "the header was not read");
    let m = missing(&header, &names);
    assert!(m.is_empty(), "functions that are not in matlab/: {m:?}");
}

#[test]
fn given_a_folder_without_one_function_when_the_test_runs_then_it_names_the_function() {
    let (header, names) = read_all();
    for name in [
        "rbf_fit",
        "aaa_eval",
        "derivative_at_u",
        "tricubic",
        "cubic_u_xq",
    ] {
        let broken: Vec<String> = names.iter().filter(|n| *n != name).cloned().collect();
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
