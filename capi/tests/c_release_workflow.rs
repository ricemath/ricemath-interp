//! Checks `.github/workflows/c-release.yml` and `docs/c-api.md` as text. No network.

use std::fs;

fn root_file(path: &str) -> Result<String, String> {
    let p = format!("{}/../{}", env!("CARGO_MANIFEST_DIR"), path);
    fs::read_to_string(&p).map_err(|e| format!("cannot read {p}: {e}"))
}

/// Returns the problems found in a workflow text. An empty list means the text is good.
fn check_workflow(w: &str) -> Vec<String> {
    let mut bad = Vec::new();
    for needle in [
        "'v*'",
        "'c-v*'",
        "workflow_dispatch:",
        "SHA256SUMS.txt",
        "sha256sum",
    ] {
        if !w.contains(needle) {
            bad.push(format!("missing {needle}"));
        }
    }
    for t in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ] {
        if !w.contains(t) {
            bad.push(format!("missing target {t}"));
        }
    }
    for line in w
        .lines()
        .filter(|l| l.trim_start().trim_start_matches("- ").starts_with("uses:"))
    {
        let spec = line.split("uses:").nth(1).unwrap_or("").trim();
        let sha = spec
            .split('@')
            .nth(1)
            .unwrap_or("")
            .split_whitespace()
            .next()
            .unwrap_or("");
        if sha.len() != 40 || !sha.chars().all(|c| c.is_ascii_hexdigit()) {
            bad.push(format!("unpinned action: {line}"));
        }
    }
    // The release job: its `if:` must need a push event and must not allow workflow_dispatch.
    match w.split("\n  release:\n").nth(1) {
        None => bad.push("no release job".into()),
        Some(job) => {
            let cond = job
                .lines()
                .find(|l| l.trim_start().starts_with("if:"))
                .unwrap_or("");
            if !cond.contains("github.event_name == 'push'") {
                bad.push("release job is not gated on a push event".into());
            }
            if cond.contains("workflow_dispatch") {
                bad.push("release job may run on workflow_dispatch".into());
            }
            if !job.contains("needs: build") {
                bad.push("release job lacks needs: build".into());
            }
        }
    }
    bad
}

#[test]
fn workflow_is_good() -> Result<(), String> {
    let bad = check_workflow(&root_file(".github/workflows/c-release.yml")?);
    assert!(bad.is_empty(), "{bad:?}");
    Ok(())
}

#[test]
fn check_fails_when_release_can_run_on_dispatch() -> Result<(), String> {
    let w = root_file(".github/workflows/c-release.yml")?.replace(
        "github.event_name == 'push' &&",
        "github.event_name == 'workflow_dispatch' ||",
    );
    assert_ne!(check_workflow(&w), Vec::<String>::new());
    Ok(())
}

#[test]
fn check_fails_when_pin_removed() -> Result<(), String> {
    let w = root_file(".github/workflows/c-release.yml")?.replace(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7",
    );
    assert!(check_workflow(&w).iter().any(|b| b.contains("unpinned")));
    Ok(())
}

#[test]
fn docs_have_prebuilt_section() -> Result<(), String> {
    let d = root_file("docs/c-api.md")?;
    for needle in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-interp/releases",
        "ricemath-interp-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        assert!(d.contains(needle), "docs/c-api.md lacks {needle}");
    }
    Ok(())
}

#[test]
fn nuget_workflow_publishes_only_on_a_version_tag_with_pinned_actions() -> Result<(), String> {
    let w = root_file(".github/workflows/nuget.yml")?;
    for needle in [
        "tags: ['v*']",
        "workflow_dispatch:",
        "environment: nuget",
        "startsWith(github.ref_name, 'v')",
        "NUGET_API_KEY is not set",
        "--skip-duplicate",
    ] {
        assert!(w.contains(needle), "nuget.yml lacks {needle}");
    }
    for rid in [
        "linux-x64",
        "linux-arm64",
        "osx-x64",
        "osx-arm64",
        "win-x64",
    ] {
        assert!(w.contains(rid), "nuget.yml lacks the platform {rid}");
    }
    for line in w.lines().filter(|l| l.contains("uses:")) {
        let spec = line.split("uses:").nth(1).unwrap_or("").trim();
        let (_, id) = spec
            .split_once('@')
            .ok_or_else(|| format!("no pin in {line}"))?;
        let id = id.split_whitespace().next().unwrap_or("");
        assert!(
            id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
            "action not pinned to a commit id: {line}"
        );
        assert!(
            !spec.starts_with("ricemath/"),
            "uses names ricemath: {line}"
        );
        assert!(
            !spec.contains(".github/workflows/"),
            "uses names a workflow: {line}"
        );
    }
    Ok(())
}
