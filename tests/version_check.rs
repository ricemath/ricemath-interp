//! Every package of the repository has the version of the crate, and the gate checks the Python one.
//!
//! The files read here are not in the crates.io package, so each test returns early without them.

#![cfg(target_os = "linux")]

use std::fs;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn read(path: &str) -> String {
    let full = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    fs::read_to_string(full).expect(path)
}

fn in_repository() -> bool {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tools/gate.sh")
        .is_file()
}

/// Tells whether a tool of the repository checks can run here.
fn tool_available(tool: &str) -> bool {
    std::process::Command::new(tool)
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok()
}

#[test]
fn manifests_and_citation_state_the_crate_version() {
    // Given the head, when the manifests and CITATION.cff are read, then each states the crate version.
    if !in_repository() {
        return;
    }
    let line = format!("\nversion = \"{VERSION}\"\n");
    for path in [
        "Cargo.toml",
        "capi/Cargo.toml",
        "wasm/Cargo.toml",
        "python/pyo3/Cargo.toml",
        "python/pyproject.toml",
    ] {
        assert!(read(path).contains(&line), "{path}");
    }
    assert!(read("CITATION.cff").contains(&format!("\nversion: {VERSION}\n")));
    assert!(read("Cargo.toml").contains("\npublish = false"));
}

#[test]
fn lock_files_state_the_crate_version_for_own_packages() {
    // Given the head, when every Cargo.lock is read, then each own package entry has the crate version.
    if !in_repository() {
        return;
    }
    for (path, names) in [
        (
            "Cargo.lock",
            &[
                "ricemath-interp",
                "ricemath-interp-capi",
                "ricemath-interp-wasm",
            ][..],
        ),
        (
            "python/pyo3/Cargo.lock",
            &["pyrmathinterp-pyo3", "ricemath-interp"][..],
        ),
    ] {
        let lock = read(path);
        for name in names {
            let entry = format!("name = \"{name}\"\nversion = \"{VERSION}\"\n");
            assert!(lock.contains(&entry), "{path}: {name}");
        }
    }
}

/// Runs the version check of the gate in `dir` and returns whether it passed.
fn gate_check_passes(dir: &Path) -> bool {
    let gate = read("tools/gate.sh");
    let (_, rest) = gate
        .split_once("<<'PY_VERSION'\n")
        .expect("version check in the gate");
    let (script, _) = rest.split_once("\nPY_VERSION\n").expect("end of the check");
    let mut child = Command::new("python3")
        .args(["-I", "-"])
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("python3");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(script.as_bytes())
        .expect("write the check");
    child.wait().expect("python3 ends").success()
}

#[test]
fn gate_check_fails_when_the_python_version_differs() {
    if !tool_available("python3") {
        eprintln!("skipped: python3 is not installed");
        return;
    }
    // Given a python/pyproject.toml with another version, when the check of the gate runs, then it fails.
    if !in_repository() {
        return;
    }
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("version_check");
    fs::create_dir_all(dir.join("python")).expect("sandbox");
    fs::write(dir.join("Cargo.toml"), read("Cargo.toml")).expect("Cargo.toml");
    let project = dir.join("python/pyproject.toml");
    let same = read("python/pyproject.toml");
    fs::write(&project, &same).expect("pyproject.toml");
    assert!(gate_check_passes(&dir));
    let line = format!("version = \"{VERSION}\"");
    for other in [
        "version = \"0.0.0\"".to_owned(),
        format!("version = \"{VERSION}.post1\""),
        String::new(),
    ] {
        fs::write(&project, same.replace(&line, &other)).expect("pyproject.toml");
        assert!(!gate_check_passes(&dir), "{other:?} passed");
    }
}
