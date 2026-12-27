//! Linux check: the shared C library has the SONAME `libricemath_interp_capi.so`, and a program linked
//! with its full path records only the short name. Needs the cdylib: `cargo build -p ricemath-interp-capi`.
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT_NAME: &str = "libricemath_interp_capi.so";

/// The shared library in the target folder that holds this test binary (target/<profile>/).
fn shared_library() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| format!("test binary path: {e}"))?;
    exe.ancestors()
        .map(|dir| dir.join(SHORT_NAME))
        .find(|candidate| candidate.exists())
        .ok_or_else(|| {
            format!(
                "missing {SHORT_NAME} above {}: build the cdylib first with cargo build -p ricemath-interp-capi",
                exe.display()
            )
        })
}

fn readelf_dynamic(file: &Path) -> Result<String, String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(file)
        .output()
        .map_err(|e| format!("run readelf -d: {e}"))?;
    if !out.status.success() {
        return Err(format!("readelf -d failed on {}", file.display()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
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
fn shared_library_has_short_soname() -> Result<(), String> {
    let so = shared_library()?;
    let dynamic = readelf_dynamic(&so)?;
    let wanted = format!("Library soname: [{SHORT_NAME}]");
    if dynamic.contains(&wanted) {
        Ok(())
    } else {
        Err(format!("no SONAME {SHORT_NAME} in:\n{dynamic}"))
    }
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() -> Result<(), String> {
    let so = shared_library()?;
    let dir = std::env::temp_dir().join(format!("capi-soname-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| format!("make test folder: {e}"))?;
    let src = dir.join("prog.c");
    std::fs::write(&src, "int main(void) { return 0; }\n")
        .map_err(|e| format!("write prog.c: {e}"))?;
    let exe = dir.join("prog");
    let status = Command::new("cc")
        .arg("-o")
        .arg(&exe)
        .arg(&src)
        .arg("-Wl,--no-as-needed")
        .arg(&so)
        .arg("-lm")
        .status()
        .map_err(|e| format!("run cc: {e}"))?;
    if !status.success() {
        return Err("cc failed".to_owned());
    }
    let names = needed(&readelf_dynamic(&exe)?);
    let _ = std::fs::remove_dir_all(&dir);
    if !names.iter().any(|n| n == SHORT_NAME) {
        return Err(format!("NEEDED lacks {SHORT_NAME}: {names:?}"));
    }
    if names.iter().any(|n| n.contains('/')) {
        return Err(format!("NEEDED keeps a path: {names:?}"));
    }
    Ok(())
}
