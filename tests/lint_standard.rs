//! Given the repository, the policy and isolated mutation checks must pass.
#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
mod common;

#[test]
fn given_repository_when_lint_self_test_runs_then_policy_and_mutations_pass() {
    let output = std::process::Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("lint standard v1: ok,"));
}
