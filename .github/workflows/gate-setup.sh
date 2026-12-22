#!/usr/bin/env bash
# Install prerequisites before the offline gate.
set -euo pipefail
cd "$(dirname "$0")/../.."
# System packages use the ubuntu-24.04 repositories.
sudo apt-get update
sudo apt-get install -y --no-install-recommends build-essential clang-tidy cppcheck perl libffi-platypus-perl libperl-critic-perl libtest2-suite-perl perltidy gnat gprbuild libaunit-dev python3-pip python3-venv octave liboctave-dev gnucobol openjdk-25-jdk-headless gcc-mingw-w64-x86-64 wine64 wine
rustup component add rustfmt clippy
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu
sudo npm install --global typescript@5.9.3
# The Excel lint config reads packages from this prefix.
npm install --prefix "${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}" --no-audit --no-fund --package-lock=false typescript@5.9.3 eslint@9.39.5 typescript-eslint@8.74.0 prettier@3.10.1 @types/node@22.20.7
python3 -m pip install --user --break-system-packages ruff==0.17.6 maturin==1.16.0 pytest==9.0.2 miss_hit==0.9.44
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
# A package outside the workspace has its own dependency graph.
while IFS= read -r -d '' lockfile; do
  cargo fetch --locked --manifest-path "${lockfile%Cargo.lock}Cargo.toml"
done < <(git ls-files -z -- Cargo.lock '**/Cargo.lock')
