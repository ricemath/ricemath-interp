//! Linux check: the shared C library has the SONAME libricemath_interp_capi.so, and a program linked
//! with its full path records only the short name. Needs the cdylib: cargo build -p ricemath-interp-capi.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT_NAME: &str = "libricemath_interp_capi.so";

/// The shared library in the profile folder of this test binary (target/<profile>/).
fn shared_library() -> PathBuf {
    let exe = std::env::current_exe().expect("test binary path");
    let profile = exe
        .parent()
        .and_then(Path::parent)
        .expect("profile folder of the test binary");
    let so = profile.join(SHORT_NAME);
    assert!(
        so.exists(),
        "missing {}: build the cdylib first with cargo build -p ricemath-interp-capi",
        so.display()
    );
    so
}

fn readelf_dynamic(file: &Path) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(file)
        .output()
        .expect("run readelf -d");
    assert!(out.status.success(), "readelf -d failed on {}", file.display());
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// The names in the NEEDED entries of a readelf -d listing.
fn needed(dynamic: &str) -> Vec<String> {
    dynamic
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .filter_map(|line| line.split('[').nth(1))
        .filter_map(|rest| rest.split(']').next())
        .map(str::to_owned)
        .collect()
}

#[test]
fn shared_library_has_short_soname() {
    let so = shared_library();
    let dynamic = readelf_dynamic(&so);
    assert!(
        dynamic.contains(&format!("Library soname: [{SHORT_NAME}]")),
        "no SONAME {SHORT_NAME} in:\n{dynamic}"
    );
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() {
    let so = shared_library();
    let dir = std::env::temp_dir().join(format!("capi-soname-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("make test folder");
    let src = dir.join("prog.c");
    std::fs::write(&src, "int main(void) { return 0; }\n").expect("write prog.c");
    let exe = dir.join("prog");
    let status = Command::new("cc")
        .arg("-o")
        .arg(&exe)
        .arg(&src)
        .arg("-Wl,--no-as-needed")
        .arg(&so)
        .arg("-lm")
        .status()
        .expect("run cc");
    assert!(status.success(), "cc failed");
    let names = needed(&readelf_dynamic(&exe));
    assert!(
        names.iter().any(|n| n == SHORT_NAME),
        "NEEDED lacks {SHORT_NAME}: {names:?}"
    );
    assert!(
        names.iter().all(|n| !n.contains('/')),
        "NEEDED keeps a path: {names:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
