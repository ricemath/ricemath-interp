# Contributing

The Go code is a port.
Behaviour comes from the Rust crate and `spec/` of this repository.
A change starts there.

## Test

- In go/, run `go test ./...`.
- For everything, run `tools/gate.sh`.

## Format and lint

`tools/gate.sh` runs `gofumpt`, `goimports`, `go vet`, `staticcheck` and `golangci-lint`.
The lint settings are in [.golangci.yml](.golangci.yml) when that file is present in the repository.

## Fixtures

The files in `go/testdata/fixtures` are copies of `tests/fixtures`.
The gate checks this.

## Problems

Report problems at https://github.com/ricemath/ricemath-interp/issues.
