// Package cosmocgo calls the Rust cosmology library through its C interface.
// It requires cgo, a C compiler, and target/release/libricemath_cosmo_capi.a
// built with cargo build --release -p ricemath-cosmo-capi from the repository root.
// It covers float64; float32 remains in the pure Go package cosmo, which is
// the default for users who do not need the exact Rust result bits.
package cosmocgo
