//! Coverage test of the Fortran folder: each double-precision function of the C header
//! `capi/include/ricemath_interp.h` has a public `rm_<name>` in `fortran/src/*.f90`, or a reason
//! in the list of exceptions below. The test fails and names the function that is not there.

use std::fs;

/// C names that Fortran offers under another name or does not offer, each with its reason.
const EXCEPTIONS: &[(&str, &str)] = &[
    (
        "status_name",
        "Fortran name: rm_status_message (returns a Fortran string)",
    ),
    (
        "version",
        "Fortran name: rm_version (returns a Fortran string)",
    ),
    (
        "error_kind",
        "the Fortran status keeps the C code; the low byte is the kind and rm_status_message names it",
    ),
    (
        "error_kind_name",
        "the Fortran status keeps the C code; rm_status_message gives the words of the kind",
    ),
    (
        "linear_values_sorted",
        "Fortran name: rm_linear_values (sorted t, one call)",
    ),
    (
        "cubic_values_sorted",
        "Fortran name: rm_cubic_values (sorted t, one call)",
    ),
    (
        "aaa_work_len",
        "the work array is allocated inside rm_aaa_fit; the caller needs no length",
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

/// True when `word` is a whole word of a `public` line of the Fortran source.
fn is_public(source: &str, word: &str) -> bool {
    source
        .lines()
        .map(str::trim_start)
        .filter(|l| l.to_ascii_lowercase().starts_with("public"))
        .any(|l| {
            l.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .any(|w| w == word)
        })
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
                    .is_some_and(|base| is_public(source, &format!("rm_{base}")))
            })
        })
        .filter(|n| !is_public(source, &format!("rm_{n}")))
        .collect()
}

fn read_all() -> (String, String) {
    let header = fs::read_to_string(format!("{}/capi/include/ricemath_interp.h", root())).unwrap();
    let mut source = String::new();
    let dir = format!("{}/fortran/src", root());
    let mut files: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    files.sort();
    for f in files {
        if f.extension().is_some_and(|e| e == "f90") {
            source.push_str(&fs::read_to_string(f).unwrap());
            source.push('\n');
        }
    }
    (header, source)
}

#[test]
fn given_the_header_when_fortran_is_read_then_each_function_is_there() {
    let (header, source) = read_all();
    assert!(header_names(&header).len() > 60, "the header was not read");
    let m = missing(&header, &source);
    assert!(m.is_empty(), "functions that are not in fortran/: {m:?}");
}

#[test]
fn given_a_folder_without_one_function_when_the_test_runs_then_it_names_the_function() {
    let (header, source) = read_all();
    for name in ["rbf_fit", "aaa_eval", "derivative_at_u", "tricubic"] {
        let word = format!("rm_{name}");
        let broken: String = source
            .lines()
            .map(|l| {
                if l.trim_start().starts_with("public") {
                    l.replace(&word, "rm_removed")
                } else {
                    l.to_string()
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
