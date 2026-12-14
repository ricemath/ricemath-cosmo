The Go package has nine parts, and all are done: package layout and `Float`, error types, dark energy and radiation and `Cosmology`, expansion rate and Hubble functions, the integrator and distances, times and volumes and angular scales, fixture replay tests, the five inverse functions, and a cgo package over the C library. The longer maintainer document is [docs/go.md](@@U@@docs/go.md).

- The Go steps of `tools/gate.sh` are `go build ./...`, `go vet ./...` and `CGO_ENABLED=1 go test -race -count=1 ./...`.
- The cross builds are for linux/arm64, darwin/arm64, windows/amd64, js/wasm and big-endian linux/s390x. Use `GOOS` and `GOARCH` with `go build ./...` in `go/`.
- The FMA rule: a product that feeds a sum is written `T(x*y) + z`, so no architecture fuses it into an FMA.
- The test in `go/pages_test.go` takes each Go example of this page, runs it, and compares its output with the block after it.

The cgo package: import `@@MOD@@/cgo` as `cosmocgo`. First run `cargo build --release -p ricemath-cosmo-capi` at the repository root. cgo and a C compiler link `target/release/libricemath_cosmo_capi.a` for exact Rust `float64` bits. Models and errors come from `cosmo`. All wrappers return `(float64, error)` and own their C error detail. With `CGO_ENABLED=0` only the package doc builds. Use pure Go by default and for `float32` or cross compilation. Choose cgo when exact Rust `float64` bits justify the C build requirements.

One run of `go test -run '^$' -bench . -benchtime 1x ./cgo/` from `go/` on an 11th Gen Intel Core i7-11850H, at z=1 for flat Lambda with radiation (single-iteration timings, for illustration):

| Benchmark | ns/op |
|---|---:|
| `BenchmarkLuminosityDistanceGo` | 3,813 |
| `BenchmarkLuminosityDistanceCgo` | 21,846 |
| `BenchmarkAgeGo` | 4,701 |
| `BenchmarkAgeCgo` | 14,792 |
