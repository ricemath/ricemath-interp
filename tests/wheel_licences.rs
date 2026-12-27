//! Wheel licence files: each step that runs `maturin build` stages the licence files first,
//! and each job that builds wheels checks them before the upload. A changed copy of the text is refused.
mod common;

use std::fs;
use std::path::Path;

const WORKFLOW: &str = ".github/workflows/wheels.yml";
const STAGE: &str = "bash tools/python/stage_licences.sh";
const CHECK: &str = "python tools/python/check_wheel_licences.py wheelhouse";

fn read_repo(rel: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(rel)).unwrap()
}

fn is_step_start(line: &str) -> bool {
    let t = line.trim_start();
    t.starts_with("- name:") || t.starts_with("- uses:")
}

/// A job key is a line with exactly two spaces of indent under `jobs:`, ending in `:`.
fn is_job_key(line: &str) -> bool {
    line.starts_with("  ")
        && !line.starts_with("   ")
        && line.trim_end().ends_with(':')
        && !line.trim().is_empty()
}

/// Returns the problems of a workflow text: a `maturin build` with no stage call earlier in its step,
/// or a job that runs `maturin build` with no check call after it.
fn workflow_problems(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut problems = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if !line.contains("maturin build") {
            continue;
        }
        let start = (0..i).rev().find(|&j| is_step_start(lines[j])).unwrap_or(0);
        if !lines[start..i].join("\n").contains(STAGE) {
            problems.push(format!(
                "line {}: maturin build with no stage call in its step",
                i + 1
            ));
        }
    }
    let mut jobs: Vec<(usize, usize)> = Vec::new();
    let keys: Vec<usize> = (0..lines.len()).filter(|&i| is_job_key(lines[i])).collect();
    for (k, &from) in keys.iter().enumerate() {
        let to = keys.get(k + 1).copied().unwrap_or(lines.len());
        jobs.push((from, to));
    }
    for (from, to) in jobs {
        let body = lines[from..to].join("\n");
        if let Some(build) = body.find("maturin build") {
            if !body[build..].contains(CHECK) {
                problems.push(format!(
                    "job at line {}: wheel build with no check call after it",
                    from + 1
                ));
            }
        }
    }
    problems
}

#[test]
fn given_workflow_when_every_build_stages_and_checks_then_no_problem() {
    let text = read_repo(WORKFLOW);
    assert!(text.contains("maturin build"));
    assert_eq!(workflow_problems(&text), Vec::<String>::new());
}

#[test]
fn given_workflow_when_a_build_step_loses_its_stage_call_then_refused() {
    let text = read_repo(WORKFLOW);
    let changed = text.replace(STAGE, "true");
    let problems = workflow_problems(&changed);
    assert_ne!(problems, Vec::<String>::new());
    assert!(problems.iter().all(|p| p.contains("no stage call")));
}

#[test]
fn given_workflow_when_a_wheel_job_loses_its_check_then_refused() {
    let text = read_repo(WORKFLOW);
    let changed = text.replace(CHECK, "true");
    let problems = workflow_problems(&changed);
    assert_ne!(problems, Vec::<String>::new());
    assert!(problems.iter().all(|p| p.contains("no check call")));
}

#[test]
fn given_workflow_when_a_stage_call_comes_after_the_build_then_refused() {
    let text = "jobs:\n  wheels:\n    steps:\n      - name: Build\n        run: |\n          maturin build\n          bash tools/python/stage_licences.sh\n";
    let problems = workflow_problems(text);
    assert!(problems.iter().any(|p| p.contains("no stage call")));
}
