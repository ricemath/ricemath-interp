//! Coverage test of the COBOL folder: each double-precision function of the C header
//! `capi/include/ricemath_interp.h` is called in a COBOL source under `cobol/` (the call
//! `CALL "rm_interp_<name>"`), or has a reason in the list of exceptions below. The test fails and
//! names the function that is not there.

use std::fs;

/// The reason that a function that takes `rm_interp_end` by value cannot be called from COBOL.
const BY_VALUE: &str = "takes the struct rm_interp_end BY VALUE; COBOL cannot pass a struct BY VALUE (see ricemath-structs.cpy)";
/// The reason for a function that only gives the length of a work space.
const LENGTH: &str = "gives only a buffer length; the COBOL program sets a fixed table size itself";

/// C names that no COBOL program calls, each with its reason.
const EXCEPTIONS: &[(&str, &str)] = &[
    ("cubic_spline_slopes", BY_VALUE),
    ("cubic_u", BY_VALUE),
    ("cubic_u_cov", BY_VALUE),
    ("cubic_u_xq", BY_VALUE),
    ("covariance_between_cubic", BY_VALUE),
    ("influence_weights_cubic", BY_VALUE),
    ("aaa_work_len", LENGTH),
    ("bspline_work_len", LENGTH),
    ("smoothing_spline_work_len", LENGTH),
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

/// True when a COBOL source has the call of `name`.
fn is_called(source: &str, name: &str) -> bool {
    source.contains(&format!("\"rm_interp_{name}\""))
}

/// The text of every `.cob` file under `dir`.
fn cobol_text(dir: &std::path::Path, text: &mut String) {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            cobol_text(&p, text);
        } else if p.extension().is_some_and(|e| e == "cob") {
            text.push_str(&fs::read_to_string(&p).unwrap());
        }
    }
}

/// The names of the header that the COBOL source text does not call and no exception covers.
fn missing(header: &str, source: &str) -> Vec<String> {
    header_names(header)
        .into_iter()
        .filter(|n| !EXCEPTIONS.iter().any(|(e, _)| e == n))
        // The number forms of this language come with their own task.
        .filter(|n| {
            !["_ratio", "_i64"].iter().any(|suffix| {
                n.strip_suffix(suffix)
                    .is_some_and(|base| is_called(source, base))
            })
        })
        .filter(|n| !is_called(source, n))
        .collect()
}

fn read_all() -> (String, String) {
    let header = fs::read_to_string(format!("{}/capi/include/ricemath_interp.h", root())).unwrap();
    let mut source = String::new();
    cobol_text(
        std::path::Path::new(&format!("{}/cobol", root())),
        &mut source,
    );
    (header, source)
}

#[test]
fn given_the_header_when_the_cobol_folder_is_read_then_each_function_is_called() {
    let (header, source) = read_all();
    assert!(header_names(&header).len() > 60, "the header was not read");
    let m = missing(&header, &source);
    assert!(m.is_empty(), "functions that are not in cobol/: {m:?}");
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
        "noise_gain",
    ] {
        let broken = source.replace(&format!("\"rm_interp_{name}\""), "\"removed\"");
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
