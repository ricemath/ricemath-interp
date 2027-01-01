//! Each plain public function has pins, edge coverage and a report item or a written reason.
mod common;

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

/// The start of each function name of the C header.
const PREFIX: &str = "rm_interp_";
/// Endings of a second form of a function. The plain function has the test.
const FORMS: [&str; 7] = [
    "_u",
    "_propagate",
    "_f32",
    "_batch",
    "_exact",
    "_ratio",
    "_i64",
];

fn read(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("cannot read {name}: {error}"))
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
}

/// Only the crate package omits the repository documentation folder.
fn repository_available() -> bool {
    if Path::new(env!("CARGO_MANIFEST_DIR")).join("docs").is_dir() {
        true
    } else {
        eprintln!(
            "skipped: docs/ is not in this package; repository report coverage is unavailable"
        );
        false
    }
}

/// Read the register through its generator, including in a fresh clone without joined files.
fn register() -> String {
    let output = Command::new("python3")
        .args([
            "-I",
            "tools/parts.py",
            "--show",
            "docs/bibliography/functions.toml",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run the register joiner");
    assert!(
        output.status.success(),
        "cannot join the function register: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("the register is UTF-8")
}

/// The plain functions of the C header and of the register of the sources.
fn plain_functions() -> BTreeSet<String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("capi/include");
    let header: String = fs::read_dir(folder)
        .expect("read capi/include")
        .map(|file| {
            fs::read_to_string(file.expect("read a C header entry").path())
                .expect("read a C header")
        })
        .collect();
    let register = register();
    let exports = header
        .split(PREFIX)
        .skip(1)
        .filter_map(|rest| rest.split_once('(').map(|(name, _)| name));
    let entries = register
        .lines()
        .filter_map(|line| line.strip_prefix("[\"")?.strip_suffix("\"]"));
    let all: BTreeSet<&str> = exports
        .chain(entries)
        .map(|name| name.rsplit("::").next().unwrap_or(name))
        .filter(|name| words(name).count() == 1)
        .collect();
    assert!(!all.is_empty(), "the public function inventory is empty");
    let second = |name: &str| {
        FORMS.iter().any(|form| {
            name.strip_suffix(form)
                .is_some_and(|base| all.contains(base))
        })
    };
    all.iter()
        .filter(|name| !second(name))
        .map(ToString::to_string)
        .collect()
}

fn missing_words(all: &BTreeSet<String>, text: &str) -> Vec<String> {
    let there: BTreeSet<&str> = words(text).collect();
    all.iter()
        .filter(|name| !there.contains(name.as_str()))
        .cloned()
        .collect()
}

/// Only report item keys and the first column of a reason row account for a function.
fn missing_report(all: &BTreeSet<String>, report: &str, gaps: &str) -> Vec<String> {
    let items = report
        .lines()
        .filter_map(|line| line.strip_prefix("{\"item\":\"")?.split_once('"'))
        .map(|(item, _)| item);
    let reasons = gaps
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once('\t'))
        .filter(|(_, reason)| !reason.trim().is_empty())
        .map(|(name, _)| name);
    let there: BTreeSet<&str> = items.chain(reasons).collect();
    all.iter()
        .filter(|name| !there.contains(name.as_str()))
        .cloned()
        .collect()
}

#[test]
fn each_function_has_a_pin_an_edge_test_and_a_place_in_the_report() {
    if !repository_available() {
        return;
    }
    let all = plain_functions();
    for what in ["tests/plain_api.rs", "tests/edge_inputs.rs"] {
        let lost = missing_words(&all, &read(what));
        assert!(lost.is_empty(), "{what} lacks {lost:?}");
    }
    let lost = missing_report(
        &all,
        &read("docs/validation-report.json"),
        &read("docs/validation-gaps.tsv"),
    );
    assert!(lost.is_empty(), "the validation report lacks {lost:?}");
}

#[test]
fn a_function_that_is_absent_is_named() {
    let all = BTreeSet::from(["alpha".to_owned(), "beta".to_owned()]);
    // Given two public functions, removing either report item identifies exactly that function.
    for (name, other) in [("alpha", "beta"), ("beta", "alpha")] {
        let report = format!("{{\"item\":\"{other}\"}}");
        assert_eq!(missing_report(&all, &report, ""), [name]);
    }
}

#[test]
fn report_coverage_requires_a_written_reason() {
    let all = BTreeSet::from(["alpha".to_owned()]);
    // Given an absent report item, its name alone is not a written reason.
    for gaps in [
        "alpha\t",
        "alpha\t  ",
        "other\tmentions alpha",
        "# alpha\treason",
    ] {
        assert_eq!(missing_report(&all, "", gaps), ["alpha"]);
    }
    assert_eq!(
        missing_report(&all, "", "alpha\tno oracle method"),
        Vec::<String>::new()
    );
    assert_eq!(
        missing_report(&all, "{\"item\":\"alpha\"}", ""),
        Vec::<String>::new()
    );
    assert_eq!(
        missing_report(&all, "{\"item\":\"other\",\"note\":\"alpha\"}", ""),
        ["alpha"]
    );
}
