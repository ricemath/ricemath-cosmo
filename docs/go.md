# The Go package

## Status

The Go port has nine parts. All nine parts are done.

| Part | Content | State |
|---|---|---|
| 1 | package layout, `Float`, error types | done |
| 2 | dark energy, radiation, `Cosmology`, density parameters | done |
| 3 | expansion rate and Hubble functions | done |
| 4 | the integrator and the comoving and angular distances | done |
| 5 | times, transverse distance, volumes, angular scales | done |
| 6 | fixture replay tests | done |
| 7 | the five inverse redshift functions and the check of the function list | done |
| 8 | this document, a checked example, the README line | done |
| 9 | a cgo package over the C library | done |

## Use

The module path is `github.com/ricemath/ricemath-cosmo-rust/go` and the package is `cosmo`. It needs Go 1.24
or newer. It uses the standard library only.

The package is not published. Use it from a clone: add a `replace` line to your `go.mod`.

```text
require github.com/ricemath/ricemath-cosmo-rust/go v0.0.0
replace github.com/ricemath/ricemath-cosmo-rust/go => ../ricemath-cosmo-rust/go
```

## API

Each function takes a pointer to the model, `*Cosmology[T]`, and returns the value and an `error`. The type
parameter `T` is `float32` or `float64`, from the type set `Float`. The units are those of the Rust crate:
km/s/Mpc for `H0`, Mpc for distances, Gyr for times, kg/m^3 for densities, and kpc/arcmin for angular scales.

`DarkEnergy` is a struct with a `Kind` (`DarkEnergyLambda`, `DarkEnergyConstantW`, `DarkEnergyW0Wa`). Make it
with the constructors `Lambda`, `ConstantW` and `W0Wa`. `NewCosmology` is `Cosmology::new`; `Flat` is
`Cosmology::flat`.

| Rust | Go |
|---|---|
| `Cosmology`, `Cosmology::flat`, `Cosmology::new` | `Cosmology`, `Flat`, `NewCosmology` |
| `DarkEnergy::{Lambda, ConstantW, W0Wa}` | `DarkEnergy`, `Lambda`, `ConstantW`, `W0Wa` |
| `Radiation` | `Radiation`, `NewRadiation`, `NoRadiation` |
| `Float` | `Float` |
| `Error::{InvalidInput, NoValue, NoConvergence}` | `InvalidInputError`, `NoValueError`, `NoConvergenceError` |
| `e_function` | `EFunction` |
| `inv_e_function` | `InvEFunction` |
| `hubble_parameter` | `HubbleParameter` |
| `critical_density` | `CriticalDensity` |
| `dark_energy_density_scale` | `DarkEnergyDensityScale` |
| `dark_energy_w` | `DarkEnergyW` |
| `omega_curvature` | `OmegaCurvature` |
| `omega_dark_energy` | `OmegaDarkEnergy` |
| `omega_matter` | `OmegaMatter` |
| `omega_neutrino` | `OmegaNeutrino` |
| `omega_photon` | `OmegaPhoton` |
| `angular_diameter_distance` | `AngularDiameterDistance` |
| `comoving_distance` | `ComovingDistance` |
| `luminosity_distance` | `LuminosityDistance` |
| `angular_diameter_distance_between` | `AngularDiameterDistanceBetween` |
| `comoving_distance_between` | `ComovingDistanceBetween` |
| `hubble_distance` | `HubbleDistance` |
| `transverse_comoving_distance` | `TransverseComovingDistance` |
| `age` | `Age` |
| `hubble_time` | `HubbleTime` |
| `lookback_time` | `LookbackTime` |
| `comoving_kpc_per_arcmin` | `ComovingKpcPerArcmin` |
| `distance_modulus` | `DistanceModulus` |
| `proper_kpc_per_arcmin` | `ProperKpcPerArcmin` |
| `comoving_volume` | `ComovingVolume` |
| `differential_comoving_volume` | `DifferentialComovingVolume` |
| `redshift_at_comoving_distance` | `RedshiftAtComovingDistance` |
| `redshift_at_luminosity_distance` | `RedshiftAtLuminosityDistance` |
| `redshift_at_distance_modulus` | `RedshiftAtDistanceModulus` |
| `redshift_at_lookback_time` | `RedshiftAtLookbackTime` |
| `redshift_at_age` | `RedshiftAtAge` |

## Errors

There are three error types and three sentinels: `InvalidInputError` with `ErrInvalidInput`, `NoValueError`
with `ErrNoValue`, and `NoConvergenceError` with `ErrNoConvergence`. Test the kind with `errors.Is` and read
the fields with `errors.As`. The texts are those of the Rust `Display`:

- `invalid input <name>: <reason>`
- `no value: <reason>`
- `no convergence: <reason>`

## Results and bits

The Go functions take the steps of the Rust code. But `math.Exp`, `math.Log1p`, `math.Pow`, `math.Sinh` and
the other transcendental functions of Go are not the libm algorithms, and Go computes the `float32` ones in
`float64`. So a Go result can differ from the Rust result in the last bits: the Go results are within the
fixture tolerances and are not bit-identical to the Rust results. The Go tests hold every result within the
`k * eps * scale` of each fixture row, the same bounds as the Rust tests.

The FMA rule: a product that feeds a sum is written `T(x*y) + z`, so no architecture fuses it into an FMA.

## Tests

The Go tests replay the fixture files of `tests/fixtures/`. The Go steps of `tools/gate.sh` are:

```text
go build ./...
go vet ./...
CGO_ENABLED=1 go test -race -count=1 ./...
```

The cross builds are for linux/arm64, darwin/arm64, windows/amd64, js/wasm and big-endian linux/s390x. Use
`GOOS` and `GOARCH` with `go build ./...` in `go/`.

## Example

The code of the example is in `go/example_test.go`. A Go test keeps this text equal to the code and to the
output of that file.

```go
c, err := cosmo.Flat(70.0, 0.3, cosmo.Lambda[float64](), cosmo.NewRadiation(2.725, 3.046))
if err != nil {
	panic(err)
}
for _, z := range []float64{1, 1100} {
	d, err := cosmo.LuminosityDistance(&c, z)
	if err != nil {
		panic(err)
	}
	fmt.Printf("z = %g: luminosity distance = %.10g Mpc\n", z, d)
}
```

```go
_, err := cosmo.Flat(-70.0, 0.3, cosmo.Lambda[float64](), cosmo.NoRadiation[float64]())
var bad *cosmo.InvalidInputError
fmt.Println(errors.Is(err, cosmo.ErrInvalidInput), errors.As(err, &bad))
fmt.Printf("input %q: %s\n", bad.Name, bad.Reason)
fmt.Println(err)

c, _ := cosmo.Flat(70.0, 0.3, cosmo.Lambda[float64](), cosmo.NoRadiation[float64]())
_, err = cosmo.DistanceModulus(&c, 0)
fmt.Println(errors.Is(err, cosmo.ErrNoValue), err)
```

The output of the two parts, one after the other:

<!-- expected output of go/example_test.go -->

```text
z = 1: luminosity distance = 6607.052377 Mpc
z = 1100: luminosity distance = 14993244.72 Mpc
true true
input "h0": must be finite and greater than 0
invalid input h0: must be finite and greater than 0
true no value: the luminosity distance is not greater than 0
```

## cgo package

The optional package `cosmocgo` has import path
`github.com/ricemath/ricemath-cosmo-rust/go/cgo`. Build the static C library from the
repository root before building or testing the package:

```sh
cargo build --release -p ricemath-cosmo-capi
```

It needs cgo and a C compiler, and links `target/release/libricemath_cosmo_capi.a`.
It wraps all 31 computing functions for `float64`, giving the exact Rust result bits.
The models and error types come from `cosmo`. Each call supplies its own error detail
struct, preserving the original field name and reason without thread-local state.
All wrappers return `(float64, error)`, including `HubbleTime` and `HubbleDistance`.
`float32` remains in the pure Go package. With `CGO_ENABLED=0`, only the package doc
is built; the cgo functions are unavailable and the pure Go package still builds.

The agreement test replays all 8,687 float64 fixture rows: 8,405 values and 282 errors.
In this run, 7,825 value rows had equal bits. Both packages meet each oracle bound;
the difference between packages is bounded by twice the row's bound.

One run of `cd go && go test -run '^$' -bench . -benchtime 1x ./cgo/`, on an
11th Gen Intel Core i7-11850H CPU, measured the following at redshift 1 for a flat
Lambda model with radiation:

| Benchmark | ns/op |
|---|---:|
| `BenchmarkLuminosityDistanceGo` | 9,028 |
| `BenchmarkLuminosityDistanceCgo` | 28,783 |
| `BenchmarkAgeGo` | 6,907 |
| `BenchmarkAgeCgo` | 8,226 |

These single-iteration timings include call overhead and are illustrative; use a
longer benchmark run for performance decisions. Choose the pure Go package by default
for a standard-library-only build, cross compilation, and `float32`. Choose `cosmocgo`
when exact agreement with the Rust bits for `float64` is required and the C build
requirements are acceptable.
