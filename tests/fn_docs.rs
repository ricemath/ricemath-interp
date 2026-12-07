//! Regression tests for the public-function rustdoc gate.
mod common;

use std::io::Write;
use std::process::{Command, Output, Stdio};

fn check(source: &str) -> Output {
    // Exercise the scanner without creating a second source tree or altering the crate.
    let script = format!("{}/tools/lint/check_fn_docs.py", env!("CARGO_MANIFEST_DIR"));
    let mut child = Command::new("python3")
        .args(["-I", &script, "--stdin", "src/nested/sample.rs"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

const DOCS: &str = "/// # Usage\n/// Call it.\n/// # Examples\n/// An example.\n/// # See also\n/// Related items.\n";

#[test]
fn given_missing_sections_when_checked_then_reports_each_function_and_line() {
    let output =
        check("pub fn first() {}\nimpl Thing {\n    pub fn second() -> Result<(), Error> {}\n}\n");
    assert_eq!(output.status.code(), Some(1));
    let errors = String::from_utf8(output.stderr).unwrap();
    assert!(
        errors.contains("src/nested/sample.rs:1: first: missing # Usage, # Examples, # See also")
    );
    assert!(errors.contains(
        "src/nested/sample.rs:3: second: missing # Usage, # Examples, # See also, # Errors"
    ));
}

#[test]
fn given_each_missing_heading_when_checked_then_fails() {
    for heading in ["Usage", "Examples", "See also"] {
        let source = format!(
            "{}pub fn value() {{}}",
            DOCS.replace(&format!("/// # {heading}\n"), "")
        );
        let output = check(&source);
        assert_eq!(output.status.code(), Some(1));
        assert!(
            String::from_utf8(output.stderr)
                .unwrap()
                .contains(&format!("missing # {heading}"))
        );
    }
}

#[test]
fn given_result_return_when_checked_then_requires_errors_only_for_return_type() {
    for result in ["Result<(), Error>", "core::result::Result<(), Error>"] {
        let source =
            format!("{DOCS}pub fn make<T>(\n input: T,\n) ->\n {result}\nwhere T: Copy {{}}\n");
        let output = check(&source);
        assert_eq!(output.status.code(), Some(1));
        assert!(
            String::from_utf8(output.stderr)
                .unwrap()
                .contains("missing # Errors")
        );
        let output = check(&format!("/// # Errors\n/// Invalid input.\n{source}"));
        assert!(output.status.success(), "{output:?}");
    }
    let output = check(&format!(
        "{DOCS}pub fn consume(input: Result<(), E>, f: fn() -> Result<(), E>) -> usize {{ 0 }}"
    ));
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_methods_attributes_and_qualifiers_when_documented_then_passes() {
    let source = format!(
        "impl Thing {{\n{DOCS}#[inline]\n#[cfg(\n feature = \"std\"\n)]\npub const fn value(&self) -> usize {{ 0 }}\n}}\n{DOCS}pub async unsafe extern \"C\" fn other() {{}}\n"
    );
    let output = check(&source);
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_non_items_and_restricted_functions_when_checked_then_ignored() {
    let source = r####"
// pub fn comment() {}
/* outer /* nested */ pub fn block() {} */
const TEXT: &str = "pub fn string() {}";
const RAW: &str = r###"pub fn raw() {}"###;
fn private() {}
pub(crate) fn internal() -> Result<(), E> {}
pub(super) fn parent() {}
"####;
    let output = check(source);
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_headings_in_examples_or_previous_items_when_checked_then_fail() {
    let source = format!(
        "{DOCS}pub struct Thing;\n/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\npub fn missing() {{}}\n"
    );
    let output = check(&source);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("missing # Usage, # Examples, # See also")
    );
}

#[test]
fn given_crate_when_linted_then_all_public_functions_pass() {
    let output = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("public functions")
    );
}

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{}", env!("CARGO_MANIFEST_DIR"), path)).unwrap()
}

#[test]
fn given_public_functions_when_docs_read_then_d45_policy_and_units_and_sources_are_stated() {
    for file in [
        "akima", "batch", "bicubic", "bilinear", "cubic", "grid", "linear", "pchip", "periodic",
        "spline",
    ] {
        let src = read(&format!("src/{file}.rs"));
        let examples = src.matches("/// # Examples").count();
        assert!(examples > 0, "{}", file);
        assert_eq!(
            src.matches("/// # Number type (D45)").count(),
            examples,
            "{file}"
        );
    }
    for spec in [
        "periodic_spline_slopes",
        "bicubic",
        "akima_slopes",
        "pchip_slopes",
    ] {
        assert!(
            read(&format!("spec/{spec}.yaml")).contains("citations"),
            "{}",
            spec
        );
    }
    for file in ["periodic", "bicubic", "bilinear", "spline", "akima"] {
        let src = read(&format!("src/{file}.rs"));
        assert!(src.contains("unit"), "{file}: units");
    }
}

#[test]
fn given_periodic_and_bicubic_when_docs_read_then_outside_rule_and_comparison_are_explicit() {
    let periodic = read("src/periodic.rs");
    assert!(periodic.contains("differs\n/// from scipy"));
    assert!(periodic.contains("continues a periodic spline periodically"));
    assert!(read("src/bicubic.rs").contains("RegularGridInterpolator(method='cubic')"));
    assert!(read("src/akima.rs").contains("w1 + w2 = 0"));
}

#[test]
fn given_upstream_inventory_when_plan_read_then_uncovered_families_are_classified_later() {
    let plan = read("PLAN.md");
    let later = plan.split("Later, not in 0.1:").nth(1).unwrap();
    for name in [
        "AAA",
        "FloaterHormannInterpolator",
        "barycentric",
        "Krogh",
        "Lagrange",
        "approximate_taylor_polynomial",
        "pade",
    ] {
        assert!(later.contains(name), "{}", name);
    }
    assert!(later.contains("no function added"));
}

/// Returns the citation problems of one spec text; empty means the evidence is complete.
fn citation_problems(spec: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let Some(block) = spec.split("\ncitations:\n").nth(1) else {
        return vec!["no citations block".to_string()];
    };
    let block: Vec<&str> = block
        .lines()
        .take_while(|l| l.starts_with(' ') || l.is_empty())
        .collect();
    let entries: Vec<&[&str]> = {
        let starts: Vec<usize> = (0..block.len())
            .filter(|&i| block[i].trim_start().starts_with("- source:"))
            .collect();
        starts
            .iter()
            .enumerate()
            .map(|(n, &s)| &block[s..*starts.get(n + 1).unwrap_or(&block.len())])
            .collect()
    };
    if entries.is_empty() {
        problems.push("citations has no entry".to_string());
    }
    let field = |e: &[&str], key: &str| -> Option<String> {
        e.iter().find_map(|l| {
            let l = l.trim_start().trim_start_matches("- ");
            l.strip_prefix(&format!("{key}:"))
                .map(|v| v.trim().trim_matches('"').to_string())
        })
    };
    for e in entries {
        let source = field(e, "source").unwrap_or_default();
        if source.is_empty() {
            problems.push("empty source".to_string());
        }
        match (field(e, "locator"), field(e, "read")) {
            (Some(loc), Some(read)) if !loc.is_empty() => {
                if read == "none" && loc != "missing" {
                    problems.push("unread source has an invented locator".to_string());
                } else if read != "none" && loc == "missing" {
                    problems.push("read source has no locator".to_string());
                }
            }
            (None, _) | (Some(_), None) => problems.push("missing locator or read".to_string()),
            _ => problems.push("empty locator".to_string()),
        }
    }
    problems
}

#[test]
fn given_every_spec_item_when_citations_checked_then_source_locator_and_read_state_are_present() {
    let mut count = 0;
    for entry in std::fs::read_dir(format!("{}/spec", env!("CARGO_MANIFEST_DIR"))).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("yaml") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let problems = citation_problems(&text);
        assert!(problems.is_empty(), "{}: {problems:?}", path.display());
        count += 1;
    }
    assert!(count >= 17, "{count}");
}

#[test]
fn given_citations_key_with_missing_content_when_checked_then_rejected() {
    let ok = "name: X\ncitations:\n  - source: \"S\"\n    locator: \"missing\"\n    read: none\nvalidation:\n";
    assert_eq!(citation_problems(ok), Vec::<String>::new());
    for bad in [
        "name: X\ncitations:\nvalidation:\n",
        "name: X\ncitations:\n  - source: \"\"\n    locator: \"missing\"\n    read: none\n",
        "name: X\ncitations:\n  - source: \"S\"\n    read: none\n",
        "name: X\ncitations:\n  - source: \"S\"\n    locator: \"p. 3\"\n    read: none\n",
        "name: X\ncitations:\n  - source: \"S\"\n    locator: \"missing\"\n    read: yes\n",
    ] {
        assert!(!citation_problems(bad).is_empty(), "{bad}");
    }
}
