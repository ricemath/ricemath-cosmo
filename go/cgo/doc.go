// Package cosmocgo calls the Rust C library for float64; float32 stays in cosmo, the default pure Go package.
// It needs cgo, a C compiler, and target/release/libricemath_cosmo_capi.a built from the repository root
// with cargo build --release -p ricemath-cosmo-capi.
//
// This package is for tests in a clone of this repository.
// First run cargo build --release -p ricemath-cosmo-capi at the repository root.
// Then run go test -tags ricemath_capi ./cgo/... in go/.
// This package does not work from the module cache.
package cosmocgo
