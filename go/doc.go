// Package cosmo calculates distances, times, densities and volumes of Friedmann-Lemaitre-Robertson-Walker
// cosmology, for float32 and float64. It is a pure Go port of the Rust crate ricemath-cosmo of this
// repository. It needs the Go standard library only. It has no cgo and no other module.
//
// # Models
//
// Make a model with [Flat] or [NewCosmology]. A model has a Hubble constant, a matter share, a dark
// energy ([Lambda], [ConstantW] or [W0Wa]) and a radiation ([NewRadiation] or [NoRadiation]).
//
// # Functions
//
// Each function takes a pointer to the model, *[Cosmology], and returns a value and an error. For
// example, [LuminosityDistance], [ComovingDistance], [Age], [LookbackTime] and [ComovingVolume].
// The five inverse functions, for example [RedshiftAtLuminosityDistance], find a redshift from a
// distance or a time.
//
// # Types
//
// The type parameter T is float32 or float64. The type set is [Float].
//
// # Units
//
// The Hubble constant is in km/s/Mpc. Distances are in Mpc. Times are in Gyr. Densities are in kg/m^3.
// Temperatures are in K.
//
// # Errors
//
// A function does not panic on bad input. It returns an error. The error types are [InvalidInputError],
// [NoValueError] and [NoConvergenceError]. Test the kind with errors.Is and the sentinels
// [ErrInvalidInput], [ErrNoValue] and [ErrNoConvergence]. Read the fields with errors.As.
//
// # Examples
//
// The examples of this page are in example_test.go. The README of the module has more examples.
package cosmo
