# Contribute to the Go package

## Where a change starts

The Go code is a port of the Rust crate. The behaviour comes from the Rust crate and from `spec/` in the repository. A change starts there. Then the Go code follows.

## Test

- In `go/`, run `go test ./...`.
- For everything, run `tools/gate.sh` at the repository root. The last line must be `GATE GREEN`.

## Format and lint

The gate runs `gofumpt -l`, `goimports -l`, `staticcheck` and `golangci-lint`. The rules of `golangci-lint` are in `.golangci.yml` in this folder. Run these tools before you send a change.

## Fixtures

The files in `testdata/fixtures` are copies of `tests/fixtures` in the repository. The gate checks this. Do not edit them by hand.

## Report a problem

Open an issue at https://github.com/ricemath/ricemath-cosmo/issues.
