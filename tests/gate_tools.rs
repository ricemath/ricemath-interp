//! `check_tools` of `tools/gate_tools.sh` names each missing tool and fails.
use std::path::PathBuf;
use std::process::Command;

fn run(script: &str, path: &str) -> Option<(i32, String)> {
    if std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1") {
        return None;
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gate_tools.sh").is_file() {
        return None;
    }
    let out = Command::new("/bin/bash")
        .arg("-c")
        .arg(format!(". tools/gate_tools.sh; {script}"))
        .current_dir(&root)
        .env("PATH", path)
        .output()
        .expect("bash runs");
    Some((
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    ))
}

#[test]
fn missing_tool_fails_and_is_named() {
    if let Some((code, err)) = run(
        "check_tools ls no-such-tool-a no-such-tool-b",
        "/usr/bin:/bin",
    ) {
        assert_eq!(code, 1);
        assert!(err.contains("MISSING TOOL: no-such-tool-a"), "{err}");
        assert!(err.contains("MISSING TOOL: no-such-tool-b"), "{err}");
        assert!(!err.contains("MISSING TOOL: ls"), "{err}");
    }
}

#[test]
fn present_tools_pass() {
    if let Some((code, err)) = run("check_tools ls cat", "/usr/bin:/bin") {
        assert_eq!(code, 0, "{err}");
    }
}

#[test]
fn path_without_one_tool_fails() {
    if let Some((code, err)) = run("check_tools bash ls", "/nonexistent") {
        assert_eq!(code, 1);
        assert!(err.contains("MISSING TOOL: ls"), "{err}");
    }
}
