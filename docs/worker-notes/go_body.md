
## Install

The package is not released today. `go get` does not work yet. Use it from a checkout of the repository.

- Go 1.24 or newer. The package uses the Go standard library only.
- The code is pure Go. It builds on Linux, macOS and Windows, and for `js/wasm`.
- The module path is `@@MOD@@` and the package name is `cosmo`.

1. Get the repository: `git clone https://github.com/ricemath/ricemath-cosmo`.
2. Add these two lines to the `go.mod` file of your program. Change the path to your checkout.

```text
require @@MOD@@ v0.0.0
replace @@MOD@@ => ../ricemath-cosmo/go
```

3. Import the package:

```go
import cosmo "@@MOD@@"
```

## Quick start

This program gets a result. It prints the luminosity distance (the distance from how bright an object looks) at redshift 1.

```go
package main

import (
	"fmt"

	cosmo "@@MOD@@"
)

func main() {
	c, err := cosmo.Flat(70.0, 0.3, cosmo.Lambda[float64](), cosmo.NoRadiation[float64]())
	if err != nil {
		panic(err)
	}
	d, err := cosmo.LuminosityDistance(&c, 1)
	if err != nil {
		panic(err)
	}
	fmt.Printf("luminosity distance at z = 1: %.6f Mpc\n", d)
}
```

```text
@@OUT@@
```

This program shows an error. The distance modulus has no value at redshift 0, so the function gives a `*NoValueError`.

```go
package main

import (
	"errors"
	"fmt"

	cosmo "@@MOD@@"
)

func main() {
	c, _ := cosmo.Flat(70.0, 0.3, cosmo.Lambda[float64](), cosmo.NoRadiation[float64]())
	_, err := cosmo.DistanceModulus(&c, 0)
	var noValue *cosmo.NoValueError
	fmt.Println(errors.Is(err, cosmo.ErrNoValue), errors.As(err, &noValue))
	fmt.Println(err)
}
```

```text
@@OUT@@
```

## Functions

Every function takes a pointer to a model, `*Cosmology[T]`. `T` is `float32` or `float64`. Most functions return the value and an `error`. `HubbleDistance` and `HubbleTime` return only the value. The examples below use this model, made as in the first quick start program:

```go
c, _ := cosmo.Flat(70.0, 0.3, cosmo.Lambda[float64](), cosmo.NoRadiation[float64]())
```

Units: `h0` in km/s/Mpc, distances in Mpc, times in Gyr, densities in kg/m^3, angular scales in kpc/arcmin.

@@INDEX@@

### Make a model

@@MODEL@@
### Use a model

@@SECS@@
## Errors

There are three error types. Each has a sentinel value for `errors.Is`.

| Type | Sentinel | Text | Meaning |
| --- | --- | --- | --- |
| `*InvalidInputError` | `ErrInvalidInput` | `invalid input <name>: <reason>` | An input is not a number, or is outside its range. The field `Name` is the input. The field `Reason` is the cause. |
| `*NoValueError` | `ErrNoValue` | `no value: <reason>` | The inputs are valid, but the result has no finite value there. The field `Reason` is the cause. |
| `*NoConvergenceError` | `ErrNoConvergence` | `no convergence: <reason>` | A repeated calculation did not finish within its limit. The field `Reason` is the cause. |

Test the kind with `errors.Is(err, cosmo.ErrNoValue)`. Read the fields with `errors.As`:

```go
_, err := cosmo.Flat(-70.0, 0.3, cosmo.Lambda[float64](), cosmo.NoRadiation[float64]())
var bad *cosmo.InvalidInputError
if errors.As(err, &bad) {
	fmt.Printf("input %q: %s\n", bad.Name, bad.Reason)
}
```

```text
@@OUT@@
```

## Number types

Each function takes the type parameter `T`. Use `float64` for the best accuracy. Use `float32` for less memory. The model and all inputs must have the same type. Go works out `T` from the model. The set of allowed types is `Float`.

```go
c32, _ := cosmo.Flat[float32](70, 0.3, cosmo.Lambda[float32](), cosmo.NoRadiation[float32]())
a, err := cosmo.Age(&c32, 1)
fmt.Printf("%.4f Gyr %v\n", a, err)
```

```text
@@OUT@@
```

A Go result can differ from the Rust result in the last bits. The Go functions follow the steps of the Rust code, but the maths functions of Go (`math.Exp`, `math.Log1p`, `math.Pow`) are not the same algorithms. Go also computes `float32` maths in `float64`. The Go results are within the test bounds. They are not bit-identical to the Rust results.

## Accuracy

The Go tests compare the package with a table of reference values. The reference values come from a computer algebra program that works with 60 digits. The tests replay 8,687 rows. Each result must be within the bound of its row. The bound is a small multiple of `eps * scale`. `eps` is the rounding step of the number type. `scale` is the size of the terms in the sum.

The largest error of the Rust core in the validation report is 51.04, in the unit `eps * scale`. The Go package keeps every result within the same bounds. The optional cgo package (see the technical notes) calls the C library. It gives the same bits as Rust for 7,825 of 8,405 values, and all its results are within the bounds. See the [validation report](@@U@@docs/validation-report.json).

## Release notes

The Go package is not released. The list below has what a Go user can see.

- Unreleased: the package `cosmo` has the same 31 functions as the Rust crate, for `float32` and `float64`. Build it from a checkout.
- Unreleased: the package uses the standard library only. The optional cgo package `cosmo/cgo` calls the C library.
- The constant `cosmo.Version` is "0.1.1", the same as the Rust crate.

For all changes of the library, read the [full change log](@@U@@CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cosmo/issues).

## Technical notes

@@TECH@@

@@FOOTER@@
