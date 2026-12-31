step "Lint script of the languages other than Rust and Python: tests, then tools/lint.sh --all"
cargo test --offline --locked $J --test lint_script
sh tools/lint.sh --all
