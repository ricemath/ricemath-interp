//! Reads the release workflows and checks that each program, variable and Java setup they need is present.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn workflows_dir() -> Option<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if dir.is_dir() {
        Some(dir)
    } else {
        println!("no .github/workflows folder here (unpacked crate); check skipped");
        None
    }
}

fn read(dir: &Path, name: &str) -> String {
    fs::read_to_string(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// Split a workflow text into (job name, job text).
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_job = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim_start().starts_with('#');
        if is_job {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn lib_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let b = text.as_bytes();
    let mut i = 0;
    while let Some(p) = text[i..].find("LIB_") {
        let s = i + p;
        let mut e = s + 4;
        while e < b.len() && (b[e].is_ascii_uppercase() || b[e].is_ascii_digit() || b[e] == b'_') {
            e += 1;
        }
        if e > s + 4 && (s == 0 || !(b[s - 1].is_ascii_alphanumeric() || b[s - 1] == b'_')) {
            names.push(text[s..e].to_string());
        }
        i = e;
    }
    names
}

fn defined(text: &str, name: &str) -> bool {
    text.lines()
        .any(|l| l.trim_start().starts_with(&format!("{name}:")))
}

/// Byte offset of the first line that starts (after blanks) with one of the programs.
fn first_call(job: &str, programs: &[&str]) -> Option<usize> {
    let mut off = 0;
    for line in job.split_inclusive('\n') {
        let t = line.trim_start();
        if !t.starts_with('#')
            && programs
                .iter()
                .any(|p| t.starts_with(&format!("{p} ")) || t.contains(&format!("-m {p} ")))
        {
            return Some(off);
        }
        off += line.len();
    }
    None
}

fn all_workflows(dir: &Path) -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = fs::read_dir(dir)
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| Path::new(n).extension().is_some_and(|x| x == "yml"))
        .map(|n| {
            let t = read(dir, &n);
            (n, t)
        })
        .collect();
    v.sort();
    v
}

#[test]
fn every_lib_name_that_is_used_is_defined() {
    let Some(dir) = workflows_dir() else { return };
    let mut bad = Vec::new();
    for (file, text) in all_workflows(&dir) {
        for n in lib_names(&text) {
            if !defined(&text, &n) {
                bad.push(format!("{file}: {n} is used and not defined"));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn lib_check_names_an_undefined_name() {
    let text = "env:\n  LIB_A: 1\njobs:\n  x:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    let undefined: Vec<_> = lib_names(text)
        .into_iter()
        .filter(|n| !defined(text, n))
        .collect();
    assert_eq!(undefined, vec!["LIB_B".to_string()]);
}

#[test]
fn cpanm_and_pytest_are_installed_before_use() {
    let Some(dir) = workflows_dir() else { return };
    let mut bad = Vec::new();
    for (file, text) in all_workflows(&dir) {
        for (job, body) in jobs(&text) {
            if let Some(at) = first_call(&body, &["cpanm"]) {
                let before = &body[..at];
                let ok = before.contains("install -y cpanminus")
                    && before.contains("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\"")
                    && before.contains("$HOME/perl5/bin\" >> \"$GITHUB_PATH\"");
                if !ok {
                    bad.push(format!(
                        "{file} job {job}: cpanm is called before its install step"
                    ));
                }
            }
            if let Some(at) = first_call(&body, &["pytest"]) {
                let before = &body[..at];
                if !before
                    .lines()
                    .any(|l| l.contains("pip install") && l.contains("pytest"))
                {
                    bad.push(format!(
                        "{file} job {job}: pytest is called before it is installed"
                    ));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn java_jobs_have_setup_java_and_no_runner_search() {
    let Some(dir) = workflows_dir() else { return };
    let mut bad = Vec::new();
    for (file, text) in all_workflows(&dir) {
        assert!(
            !text.contains("JAVA_HOME_"),
            "{file}: names a JAVA_HOME_ variable of the machine"
        );
        for (job, body) in jobs(&text) {
            if let Some(at) = first_call(&body, &["javac", "java", "mvn"]) {
                let before = &body[..at];
                if !before.contains("actions/setup-java@b6effb05e454b25005698d916606bdc6ffcbf961") {
                    bad.push(format!("{file} job {job}: Java is used before setup-java"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The `run:` text of the step with this name.
fn step_run(text: &str, name: &str) -> String {
    let mut lines = text.lines();
    let mut found = false;
    for l in lines.by_ref() {
        if l.contains(&format!("name: {name}")) {
            found = true;
            break;
        }
    }
    assert!(found, "step {name} is not in the workflow");
    for l in lines.by_ref() {
        if l.trim() == "run: |" {
            break;
        }
    }
    let mut out = String::new();
    for l in lines {
        if l.trim().is_empty() {
            out.push('\n');
        } else if let Some(rest) = l.strip_prefix("          ") {
            out.push_str(rest);
            out.push('\n');
        } else {
            break;
        }
    }
    out
}

fn run_verify(script: &str, tag_ref: &str, tarball: &str, tag: &str) -> (bool, String) {
    let tmp = std::env::temp_dir().join(format!("rm_cpan_{}_{}", std::process::id(), tag));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(tmp.join("dist")).unwrap();
    fs::write(tmp.join("dist").join(tarball), "").unwrap();
    let env_file = tmp.join("env.txt");
    fs::write(&env_file, "").unwrap();
    let st = Command::new("bash")
        .arg("-c")
        .arg(script)
        .current_dir(&tmp)
        .env("TAG_REF", tag_ref)
        .env("GITHUB_ENV", &env_file)
        .output()
        .expect("bash runs");
    let env = fs::read_to_string(&env_file).unwrap();
    let _ = fs::remove_dir_all(&tmp);
    (st.status.success(), env)
}

#[test]
fn cpan_tag_check_compares_both_sides_without_v() {
    let Some(dir) = workflows_dir() else { return };
    let script = step_run(
        &read(&dir, "cpan.yml"),
        "Verify the tag version matches the tarball",
    );
    let tarball = "Math-RiceMath-Interp-v0.2.0.tar.gz";
    for (i, tag) in ["refs/tags/v0.2.0", "refs/tags/perl-v0.2.0"]
        .iter()
        .enumerate()
    {
        let (ok, env) = run_verify(&script, tag, tarball, &format!("ok{i}"));
        assert!(ok, "tag {tag} must pass");
        assert!(
            env.contains("VERSION=v0.2.0"),
            "MetaCPAN version keeps the v: {env}"
        );
    }
    let (ok, _) = run_verify(&script, "refs/tags/v0.2.1", tarball, "bad");
    assert!(!ok, "tag v0.2.1 must fail");
}
