//! Tests of `tools/lint.sh` in a temporary git repository with a fake linter on a small PATH.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The root of the repository, or `None` when `tools/` is absent (the unpacked crate file).
fn script() -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        println!("lint_script: folder tools/ is absent (unpacked crate file); test passes");
        return None;
    }
    Some(root.join("tools/lint.sh"))
}

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
        .status()
        .expect("git runs");
    assert!(status.success(), "git {args:?} failed");
}

/// A fake tool: a shell script that exits with `code`.
fn fake(bin: &Path, name: &str, code: i32) {
    let path = bin.join(name);
    fs::write(&path, format!("#!/bin/sh\nexit {code}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
}

/// A temporary repository with the script, the folders `go` and `perl`, and one commit.
fn setup(tag: &str, perlcritic_code: i32) -> Option<(PathBuf, PathBuf)> {
    let script = script()?;
    let base = std::env::temp_dir().join(format!("lint_script_{}_{tag}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let repo = base.join("repo");
    let bin = base.join("bin");
    fs::create_dir_all(repo.join("tools")).unwrap();
    fs::create_dir_all(repo.join("go")).unwrap();
    fs::create_dir_all(repo.join("perl/lib")).unwrap();
    fs::create_dir_all(&bin).unwrap();
    fs::copy(&script, repo.join("tools/lint.sh")).unwrap();
    fs::write(repo.join("go/a.go"), "package a\n").unwrap();
    fs::write(repo.join("perl/lib/A.pm"), "1;\n").unwrap();
    for name in ["gofmt", "go", "golangci-lint", "podchecker"] {
        fake(&bin, name, 0);
    }
    fake(&bin, "perlcritic", perlcritic_code);
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "first"]);
    git(&repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    Some((repo, bin))
}

fn run(repo: &Path, bin: &Path, args: &[&str]) -> Output {
    let path = format!("{}:/usr/bin:/bin", bin.display());
    Command::new("sh")
        .arg("tools/lint.sh")
        .args(args)
        .current_dir(repo)
        .env_clear()
        .env("PATH", path)
        .env("HOME", repo.join("no-home"))
        .output()
        .expect("sh runs")
}

fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn clean_branch_names_no_language() {
    let Some((repo, bin)) = setup("clean", 0) else {
        return;
    };
    let out = run(&repo, &bin, &[]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(!text(&out).contains("lint: "), "{}", text(&out));
}

#[test]
fn new_file_lints_only_its_language() {
    let Some((repo, bin)) = setup("new", 0) else {
        return;
    };
    fs::write(repo.join("perl/lib/B.pm"), "1;\n").unwrap();
    let out = run(&repo, &bin, &[]);
    let log = text(&out);
    assert!(out.status.success(), "{log}");
    assert!(log.contains("lint: perl is done"), "{log}");
    assert!(!log.contains("lint: go"), "{log}");
}

#[test]
fn finding_exits_1_and_names_the_language() {
    let Some((repo, bin)) = setup("red", 1) else {
        return;
    };
    let out = run(&repo, &bin, &["perl"]);
    let log = text(&out);
    assert_eq!(out.status.code(), Some(1), "{log}");
    assert!(log.contains("lint: perl has findings"), "{log}");
}

#[test]
fn missing_tool_fails() {
    let Some((repo, bin)) = setup("missing", 0) else {
        return;
    };
    fs::remove_file(bin.join("golangci-lint")).unwrap();
    fs::remove_file(bin.join("gofmt")).unwrap();
    let out = run(&repo, &bin, &["go"]);
    let log = text(&out);
    assert_eq!(out.status.code(), Some(1), "{log}");
    assert!(log.contains("lint: go has findings"), "{log}");
}
