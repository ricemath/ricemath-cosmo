// Package cosmocgo calls the Rust C library for float64; float32 stays in cosmo, the default pure Go package.
// It needs cgo, a C compiler, and target/release/libricemath_cosmo_capi.a built from the repository root
// with cargo build --release -p ricemath-cosmo-capi.
package cosmocgo
