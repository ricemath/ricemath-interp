//! Checks `.github/workflows/release-ci.yml` as text: each job tests the unpacked crate package. No network.

use std::fs;

fn workflow() -> String {
    let p = format!(
        "{}/../.github/workflows/release-ci.yml",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = fs::read_to_string(&p).unwrap_or_default();
    assert!(!text.is_empty(), "cannot read {p}");
    text
}

/// Returns the text of one job: from its header line to the next job header.
fn job<'a>(text: &'a str, name: &str) -> &'a str {
    let header = format!("\n  {name}:\n");
    let found = text.find(&header);
    assert!(found.is_some(), "no job {name}");
    let start = found.unwrap_or(0);
    let rest = &text[start + 1..];
    // The next job header is a line with exactly two spaces, a name and a colon.
    let mut offset = 0;
    let mut end = rest.len();
    for (i, line) in rest.split_inclusive('\n').enumerate() {
        if i > 0
            && line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
        {
            end = offset;
            break;
        }
        offset += line.len();
    }
    &rest[..end]
}

#[test]
fn each_job_tests_the_unpacked_package() {
    // Given release-ci.yml, when the jobs native, musl and emulated are read, then each unpacks the crate and tests it.
    let w = workflow();
    for name in ["native", "musl", "emulated"] {
        let j = job(&w, name);
        assert!(
            j.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}: no cargo package"
        );
        assert!(j.contains("tar -xzf"), "{name}: no unpack");
        assert!(
            j.contains("package-test"),
            "{name}: no package-test target dir"
        );
    }
    assert!(job(&w, "emulated").contains("cross test --release --target ${{ matrix.target }}"));
    assert!(job(&w, "emulated").contains("CROSS_CONFIG=\"$GITHUB_WORKSPACE/.github/cross.toml\""));
}

#[test]
fn native_and_musl_check_for_exactly_one_crate_file() {
    // Given release-ci.yml, when the native and musl jobs are read, then each checks for exactly one .crate file.
    let w = workflow();
    for name in ["native", "musl"] {
        assert!(
            job(&w, name).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
}

#[test]
fn windows_path_goes_through_cygpath() {
    // Given release-ci.yml, when the native job is read, then the Windows path goes through cygpath.
    let w = workflow();
    assert!(job(&w, "native").contains("cygpath -u"));
}

fn c_test_files() -> Result<Vec<String>, String> {
    let dir = format!("{}/tests", env!("CARGO_MANIFEST_DIR"));
    let entries = fs::read_dir(&dir).map_err(|error| format!("cannot read {dir}: {error}"))?;
    let mut files: Vec<String> = entries
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("cannot read entry under {dir}: {error}"))?
        .into_iter()
        .filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "rs"))
        .filter_map(|path| {
            path.file_name()
                .map(|name| name.to_string_lossy().into_owned())
        })
        .collect();
    files.sort();
    Ok(files)
}

fn exception_lines(w: &str) -> Vec<&str> {
    w.split_once("LIB_CAPI_TEST_EXCEPTIONS: |")
        .map_or("", |(_, rest)| {
            rest.split_once("\n  LIB_").map_or(rest, |(list, _)| list)
        })
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect()
}

/// Checks that each C integration-test target is run or has a documented exception.
fn uncovered_tests(w: &str, files: &[String]) -> Vec<String> {
    let suite_commands = [
        "cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"",
        "CROSS_CONFIG=\"$GITHUB_WORKSPACE/.github/cross.toml\" cross test --release --locked -p \"$LIB_CAPI_PACKAGE\" --target ${{ matrix.target }}",
    ];
    let full_suite = ["native", "musl"]
        .iter()
        .all(|name| job(w, name).contains(suite_commands[0]))
        && job(w, "emulated").contains(suite_commands[1]);
    let exceptions = exception_lines(w);
    let mut uncovered = Vec::new();
    for file in files {
        let target = file.trim_end_matches(".rs");
        if full_suite
            || exceptions.iter().any(|line| {
                line.split_once(':').is_some_and(|(name, reason)| {
                    name.ends_with(target) && !reason.trim().is_empty()
                })
            })
        {
            continue;
        }
        uncovered.push(file.clone());
    }
    uncovered
}

fn coverage_is_valid(w: &str, files: &[String]) -> bool {
    let suite_runs = ["native", "musl"].iter().all(|name| {
        job(w, name).contains("cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"")
    }) && job(w, "emulated").contains(
        "CROSS_CONFIG=\"$GITHUB_WORKSPACE/.github/cross.toml\" cross test --release --locked -p \"$LIB_CAPI_PACKAGE\" --target ${{ matrix.target }}",
    );
    let exceptions = exception_lines(w);
    suite_runs
        && files.iter().all(|file| {
            file != "page_examples.rs"
                || exceptions.iter().any(|line| {
                    line.split_once(':').is_some_and(|(name, reason)| {
                        name.ends_with(
                            "page_examples::every_c_example_prints_the_output_on_the_page",
                        ) && !reason.trim().is_empty()
                    })
                })
        })
}

#[test]
fn every_c_test_file_runs_on_each_platform_job() -> Result<(), String> {
    // Given capi/tests and release-ci.yml, when test files are compared with the platform jobs, then none is uncovered.
    let files = c_test_files()?;
    assert!(
        files.contains(&"rational.rs".to_string()),
        "new test fixture missing"
    );
    let missing = uncovered_tests(&workflow(), &files);
    assert!(
        missing.is_empty(),
        "C tests not run in every platform job: {missing:?}"
    );
    Ok(())
}

#[test]
fn old_workflow_is_rejected_when_a_test_is_not_named() -> Result<(), String> {
    // Given the old named-target workflow, when test coverage is checked, then rational.rs is reported.
    let old = workflow().replace(
        "cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"",
        "cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\" --test aaa --test derivs_uncertain --test grids --test replay --test splines --test threads",
    ).replace(
        "CROSS_CONFIG=\"$GITHUB_WORKSPACE/.github/cross.toml\" cross test --release --locked -p \"$LIB_CAPI_PACKAGE\" --target ${{ matrix.target }}",
        "CROSS_CONFIG=\"$GITHUB_WORKSPACE/.github/cross.toml\" cross test --release --locked -p \"$LIB_CAPI_PACKAGE\" --test aaa --test derivs_uncertain --test grids --test replay --test splines --test threads --target ${{ matrix.target }}",
    );
    let files = c_test_files()?;
    let missing = uncovered_tests(&old, &files);
    assert!(
        missing.contains(&"rational.rs".to_string()),
        "old workflow accepted: {missing:?}"
    );
    Ok(())
}

#[test]
fn new_c_test_file_without_exception_is_rejected() {
    // Given a workflow without full-suite commands, when a new C test file has no exception, then coverage validation rejects it.
    let w = workflow()
        .replace("cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"", "cargo test --lib")
        .replace("CROSS_CONFIG=\"$GITHUB_WORKSPACE/.github/cross.toml\" cross test --release --locked -p \"$LIB_CAPI_PACKAGE\" --target ${{ matrix.target }}", "cross test --lib");
    let files = vec!["aaa.rs".to_string(), "new_case.rs".to_string()];
    assert!(!coverage_is_valid(&w, &files));
}

#[test]
fn exception_without_reason_does_not_count() {
    // Given an exception entry without a reason, when coverage is checked, then its test remains uncovered.
    let w = workflow().replace(
        "page_examples::every_c_example_prints_the_output_on_the_page: needs a native Unix C compiler and executable",
        "page_examples::every_c_example_prints_the_output_on_the_page:",
    );
    let files = vec!["page_examples.rs".to_string()];
    assert!(!coverage_is_valid(&w, &files));
}

#[test]
fn host_c_example_test_has_a_named_platform_exception() {
    // Given the workflow exception list, when the host C test is unavailable, then its name and reason are recorded.
    let w = workflow();
    let exceptions = exception_lines(&w);
    assert!(
        exceptions.iter().any(|line| {
            line.starts_with("page_examples::every_c_example_prints_the_output_on_the_page:")
                && line.contains("native Unix C compiler and executable")
        }),
        "host C test exception needs a name and reason"
    );
}
