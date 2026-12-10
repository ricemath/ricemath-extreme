# Contributing

The Go code is a port. The behaviour comes from the Rust crate and `spec/` of the repository. A change starts there.

## Test

- In `go/`, run `go test ./...`.
- For everything, run `tools/gate.sh` in the repository root. The last line must be `GATE GREEN`.

## Format and lint

`tools/gate.sh` runs `gofumpt`, `goimports`, `go vet`, `staticcheck` and `golangci-lint` with `go/.golangci.yml`. Run these before you propose a change.

## Fixtures

The files in `go/testdata/fixtures` are copies of `tests/fixtures`. The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-extreme/issues.
