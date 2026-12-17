import re
def patch(path, names, tool):
    s=open(path).read()
    for n in names:
        pat=re.compile(r'(fn '+re.escape(n)+r'\(\) \{\n)')
        assert pat.search(s),(path,n)
        s=pat.sub(lambda m:m.group(1)+'    if !tool_available("%s") {\n        eprintln!("skipped: %s is not installed");\n        return;\n    }\n'%(tool,tool),s,1)
    helper='''/// Tells whether a tool of the repository checks can run here.
fn tool_available(tool: &str) -> bool {
    std::process::Command::new(tool)
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok()
}

'''
    i=s.index('#[test]')
    s=s[:i]+helper+s[i:]
    open(path,'w').write(s)
patch('tests/fn_docs.rs',['given_missing_sections_when_checked_then_reports_each_function_and_line','given_each_missing_heading_when_checked_then_fails','given_result_return_when_checked_then_requires_errors_only_for_return_type','given_methods_attributes_and_qualifiers_when_documented_then_passes','given_non_items_and_restricted_functions_when_checked_then_ignored','given_headings_in_examples_or_previous_items_when_checked_then_fail','given_crate_when_linted_then_all_public_functions_pass'],'python3')
patch('tests/lint_standard.rs',['given_repository_when_lint_self_test_runs_then_policy_and_mutations_pass','given_oracle_inputs_when_methods_run_then_exact_properties_and_callers_hold'],'python3')
patch('tests/oracle_density.rs',['density_sampling_and_output_policy'],'python3')
patch('tests/version_check.rs',['gate_check_fails_when_the_python_version_differs'],'python3')
