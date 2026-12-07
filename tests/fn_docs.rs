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

/// One citation: source, locator and read state.
type Citation = (String, String, String);

/// The citation entries of the `citations:` block of one spec text.
fn spec_citations(spec: &str) -> Vec<Citation> {
    let Some(block) = spec.split("\ncitations:\n").nth(1) else {
        return Vec::new();
    };
    citation_entries(
        block
            .lines()
            .take_while(|l| l.starts_with(' ') || l.is_empty()),
    )
}

/// Reads `- source:`, `locator:` and `read:` lines (YAML or doc list) into entries.
fn citation_entries<'a>(lines: impl Iterator<Item = &'a str>) -> Vec<Citation> {
    let mut out: Vec<Citation> = Vec::new();
    for line in lines {
        let l = line.trim().trim_start_matches("- ");
        let Some((key, value)) = l.split_once(':') else {
            continue;
        };
        let value = value.trim().trim_matches('`').trim_matches('"').to_string();
        match key {
            "source" => out.push((value, String::new(), String::new())),
            "locator" => {
                if let Some(e) = out.last_mut() {
                    e.1 = value;
                }
            }
            "read" => {
                if let Some(e) = out.last_mut() {
                    e.2 = value;
                }
            }
            _ => {}
        }
    }
    out
}

/// A public item of a source file: its name, the spec name it answers to, its line and the
/// entries of the `# Citation` section of its doc (`None` when the doc has no such section).
struct DocItem {
    name: String,
    owner: String,
    line: usize,
    citations: Option<Vec<Citation>>,
}

/// The name of the type of an `impl` line (`impl<'a, T: Float> Linear<'a, T> {` gives `Linear`).
fn impl_type(line: &str) -> String {
    let mut rest = line.trim_start().trim_start_matches("impl");
    if rest.starts_with('<') {
        let mut depth = 0;
        for (i, c) in rest.char_indices() {
            match c {
                '<' => depth += 1,
                '>' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                rest = &rest[i + 1..];
                break;
            }
        }
    }
    if let Some((_, after)) = rest.split_once(" for ") {
        rest = after;
    }
    rest.trim_start()
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect()
}

/// The name of a public item declared on `line`, if it declares one.
fn public_item(line: &str) -> Option<String> {
    let mut rest = line.trim_start().strip_prefix("pub ")?;
    for word in ["const fn ", "fn ", "struct ", "enum ", "trait ", "const "] {
        if let Some(r) = rest.strip_prefix(word) {
            rest = r;
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            return (!name.is_empty()).then_some(name);
        }
    }
    None
}

/// Lists the public items of one source text with their citation sections. Methods inside an
/// `impl` answer to the spec of their type; an indented item outside an `impl` is private.
fn doc_items(src: &str) -> Vec<DocItem> {
    let lines: Vec<&str> = src.lines().collect();
    let mut items = Vec::new();
    let mut owner: Option<String> = None;
    for (i, line) in lines.iter().enumerate() {
        if line.starts_with("impl") {
            owner = Some(impl_type(line));
        } else if line.starts_with('}') {
            owner = None;
        }
        let Some(name) = public_item(line) else {
            continue;
        };
        let indented = line.starts_with(' ');
        if indented && owner.is_none() {
            continue;
        }
        let mut start = i;
        while start > 0 {
            let prev = lines[start - 1].trim_start();
            if prev.starts_with("///") || prev.starts_with("#[") {
                start -= 1;
            } else {
                break;
            }
        }
        let doc: Vec<&str> = lines[start..i]
            .iter()
            .filter_map(|l| l.trim_start().strip_prefix("///"))
            .map(str::trim)
            .collect();
        let citations = doc.iter().position(|l| *l == "# Citation").map(|at| {
            citation_entries(
                doc[at + 1..]
                    .iter()
                    .take_while(|l| !l.starts_with("# "))
                    .copied(),
            )
        });
        items.push(DocItem {
            owner: if indented {
                owner.clone().unwrap_or_default()
            } else {
                name.clone()
            },
            name,
            line: i + 1,
            citations,
        });
    }
    items
}

/// Returns one problem line per item whose doc citation is missing or incomplete.
fn doc_citation_problems(file: &str, src: &str) -> Vec<String> {
    let mut problems = Vec::new();
    for item in doc_items(src) {
        let at = format!("{file}:{}: {}", item.line, item.name);
        let Some(entries) = item.citations else {
            problems.push(format!("{at}: no # Citation section"));
            continue;
        };
        if entries.is_empty() {
            problems.push(format!("{at}: # Citation has no source"));
        }
        for (source, locator, read) in entries {
            if source.is_empty() || locator.is_empty() || read.is_empty() {
                problems.push(format!("{at}: source, locator or read state missing"));
            } else if read == "none" && locator != "missing" {
                problems.push(format!("{at}: unread source with locator {locator}"));
            } else if !["none", "direct", "via"].contains(&read.as_str()) {
                problems.push(format!("{at}: read state {read} unknown"));
            }
        }
    }
    problems
}

/// The source files of the crate with their text.
fn src_files() -> Vec<(String, String)> {
    let mut files: Vec<(String, String)> =
        std::fs::read_dir(format!("{}/src", env!("CARGO_MANIFEST_DIR")))
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("rs"))
            .map(|p| {
                let name = p.file_name().unwrap().to_string_lossy().into_owned();
                (format!("src/{name}"), std::fs::read_to_string(&p).unwrap())
            })
            .collect();
    files.sort();
    files
}

/// Items of the shared API with no spec in `spec/`.
const NO_SPEC: [&str; 3] = ["Error", "Float", "VERSION"];

#[test]
fn given_every_public_item_and_method_when_doc_read_then_it_has_a_citation_section() {
    let mut count = 0;
    let mut problems = Vec::new();
    for (file, src) in src_files() {
        count += doc_items(&src).len();
        problems.extend(doc_citation_problems(&file, &src));
    }
    assert!(problems.is_empty(), "{problems:#?}");
    // 13 functions, 18 methods, 4 types of the specs, and Error, Float, VERSION.
    assert!(count >= 38, "{count}");
}

#[test]
fn given_each_public_item_doc_when_compared_with_its_spec_then_citations_are_equal() {
    let mut specs = std::collections::BTreeMap::new();
    for entry in std::fs::read_dir(format!("{}/spec", env!("CARGO_MANIFEST_DIR"))).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("yaml") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let name = text
            .lines()
            .find_map(|l| l.strip_prefix("name:"))
            .unwrap()
            .trim()
            .to_string();
        specs.insert(name, spec_citations(&text));
    }
    let mut seen = std::collections::BTreeSet::new();
    for (file, src) in src_files() {
        for item in doc_items(&src) {
            let doc = item.citations.unwrap_or_default();
            if let Some(spec) = specs.get(&item.owner) {
                assert_eq!(&doc, spec, "{file}:{}: {}", item.line, item.name);
                seen.insert(item.owner);
            } else {
                assert!(
                    NO_SPEC.contains(&item.owner.as_str()),
                    "{file}:{}: {} has no spec",
                    item.line,
                    item.name
                );
                assert_eq!(doc.len(), 1, "{}", item.name);
                assert!(doc[0].0.starts_with("no formula"), "{}", item.name);
                assert_eq!((doc[0].1.as_str(), doc[0].2.as_str()), ("missing", "none"));
            }
        }
    }
    let missing: Vec<&String> = specs.keys().filter(|k| !seen.contains(*k)).collect();
    assert!(
        missing.is_empty(),
        "specs with no documented item: {missing:?}"
    );
}

#[test]
fn given_doc_without_citation_or_with_invented_locator_when_checked_then_item_reported() {
    let good = "/// Text.\n///\n/// # Citation\n///\n/// - source: `S`\n/// - locator: `missing`\n/// - read: `none`\n///\n/// # Examples\n#[inline]\npub fn good() {}\n";
    assert_eq!(
        doc_citation_problems("src/a.rs", good),
        Vec::<String>::new()
    );
    let cases = [
        (
            "/// Text.\n/// # Examples\npub fn bare() {}\n",
            "bare: no # Citation",
        ),
        (
            "/// # Citation\n/// - source: `S`\n/// - locator: `p. 3`\n/// - read: `none`\npub struct Unread;\n",
            "Unread: unread source with locator p. 3",
        ),
        (
            "/// # Citation\n/// - source: `S`\n/// - read: `none`\npub enum NoLoc {}\n",
            "NoLoc: source, locator or read state missing",
        ),
        (
            "/// # Citation\n///\n/// # Examples\npub const EMPTY: u8 = 0;\n",
            "EMPTY: # Citation has no source",
        ),
        (
            "impl<'a, T> Thing<'a, T> {\n    /// Doc.\n    pub fn method(&self) {}\n}\n",
            "method: no # Citation",
        ),
    ];
    for (src, want) in cases {
        let problems = doc_citation_problems("src/a.rs", src);
        assert!(
            problems.iter().any(|p| p.contains(want)),
            "{want}: {problems:?}"
        );
    }
    let methods = doc_items(
        "impl<'a, T: Float> Linear<'a, T> {\n    pub fn new() {}\n}\nmod sealed {\n    pub trait Sealed {}\n}\n",
    );
    assert_eq!(methods.len(), 1);
    assert_eq!(
        (methods[0].name.as_str(), methods[0].owner.as_str()),
        ("new", "Linear")
    );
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
