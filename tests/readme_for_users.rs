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
    // Given the README, when its headings are found, then the Languages line and the description come before Install, and the sections follow in order.
    let languages = README.find("**Languages:**").expect("Languages line");
    let install = heading_position("## Install").expect("## Install");
    assert!(languages < install, "Languages line is after Install");
    let mut previous = install;
    for heading in [
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let at = heading_position(heading).unwrap_or_else(|| panic!("missing {heading}"));
        assert!(previous < at, "{heading} is out of order");
        previous = at;
    }
    let add = README
        .find("cargo add ricemath-interp")
        .expect("cargo add line");
    let quick = heading_position("## Quick start").unwrap();
    assert!(
        install < add && add < quick,
        "cargo add is not under ## Install"
    );
    assert!(heading_position("## Other languages").is_none());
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
fn readme_has_footer_release_dates_and_no_progress_text() {
    // Given the README, when it is searched, then it has release notes with dates, the footer and no status text.
    assert!(README.contains("**0.1.2 (2026-12-14)**"));
    assert!(README.contains("**0.1.1 (2026-12-08)**"));
    assert!(README.contains("**0.1.0 (2026-12-08)**"));
    assert!(README.contains("https://justanyone.com"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    for text in ["not yet published", "PENDING", "Other languages"] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}
