//! The README is the crate page on crates.io: it is written for users of the crate.

const README: &str = include_str!("../README.md");

/// Returns the byte position of a heading line that is exactly `heading`.
fn heading_position(heading: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == heading {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

#[test]
fn readme_starts_with_the_crate_name_and_a_description() {
    // Given the README, when its first lines are read, then the crate name and a description come first.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-interp"));
    assert_eq!(lines.next(), Some(""));
    let first = lines.next().expect("a description paragraph");
    assert!(!first.starts_with('#') && !first.starts_with('<') && !first.is_empty());
}

#[test]
fn readme_sections_are_in_order_and_install_uses_cargo_add() {
    // Given the README, when its headings are found, then Install, Example and Citations come in this order.
    let install = heading_position("## Install").expect("## Install");
    let example = heading_position("## Example").expect("## Example");
    let citations = heading_position("## Citations and licence").expect("## Citations and licence");
    assert!(install < example && example < citations);
    let add = README
        .find("cargo add ricemath-interp")
        .expect("cargo add line");
    assert!(
        install < add && add < example,
        "cargo add is not under ## Install"
    );
    if let Some(other) = heading_position("## Other languages") {
        assert!(
            example < other,
            "## Other languages comes before ## Example"
        );
    }
}

#[test]
fn readme_has_no_text_about_the_work_on_the_repository() {
    // Given the README, when it is searched, then no factory, branch, owner or publish-state text occurs.
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

#[test]
fn readme_has_one_section_with_status_and_link_for_each_language() {
    // Given the README, when Other languages is read, then each language has a header, a status and a link.
    let languages = [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ];
    let mut previous = heading_position("## Other languages").expect("## Other languages");
    let end = heading_position("## Citations and licence").expect("## Citations and licence");
    for (index, (heading, document)) in languages.iter().enumerate() {
        let start = heading_position(heading).unwrap_or_else(|| panic!("missing {heading}"));
        assert!(previous < start, "{heading} is out of order");
        let stop = languages
            .get(index + 1)
            .and_then(|(next, _)| heading_position(next))
            .unwrap_or(end);
        let section = &README[start..stop];
        assert!(
            section.contains("Status: complete, not yet published.")
                || section.contains("Status: partial."),
            "{heading}: no status"
        );
        assert!(
            section.contains(&format!("](docs/{})", &document["docs/".len()..])),
            "{heading}: no link to {document}"
        );
        previous = start;
    }
}
