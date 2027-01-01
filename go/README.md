# ricemath-cosmo, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cosmo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-cosmo/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-cosmo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cosmo/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cosmo/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cosmo/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cosmo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cosmo/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cosmo/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cosmo/blob/main/vb/README.md)

`ricemath-cosmo` is a library that does the maths of the expanding universe. You give it a model of the universe and the redshift of a far object. It tells you how far away the object is, how old its light is and how big it looks. Astronomers use it to plan sky surveys and to read their measurements. Students use it to learn how the universe grows. For example, a galaxy has a redshift of 1. The library tells you its distance in Mpc and the age of the universe when its light left.

This page is for the Go package `cosmo`. It is a pure Go port of the Rust library. It has the same 31 functions.

Words used on this page:

- **Redshift (`z`)**: a number that tells how much the light of an object is stretched. A larger redshift means a farther and older object.
- **Mpc**: a megaparsec, a length of about 3.26 million light-years.
- **Gyr**: a gigayear, one billion years.
- **Hubble constant (`h0`)**: the expansion rate of the universe today, in km/s for each Mpc of distance.
- **Matter share (`om0`)**: the part of the total density of the universe that is matter.

## Install

Install the package from the module proxy:

```text
go get ricemath.com/cosmo@latest
```

- Go 1.24 or newer. The package uses the Go standard library only.
- The code is pure Go. It needs no cgo and no other module. It builds on Linux, macOS and Windows, and for `js/wasm`.
- The module path is `ricemath.com/cosmo` and the package name is `cosmo`.
- For more steps, read [INSTALL.md](INSTALL.md).

Import the package:

```go
import cosmo "ricemath.com/cosmo"
```

## Quick start

This program gets a result. It prints the luminosity distance (the distance from how bright an object looks) at redshift 1.

```go
package main

import (
	"fmt"

	cosmo "ricemath.com/cosmo"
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
luminosity distance at z = 1: 6607.657612 Mpc
```

This program shows an error. The distance modulus has no value at redshift 0, so the function gives a `*NoValueError`.

```go
package main

import (
	"errors"
	"fmt"

	cosmo "ricemath.com/cosmo"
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
true true
no value: the luminosity distance is not greater than 0
```

This part shows two redshifts. It uses a flat model with radiation.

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

```text
z = 1: luminosity distance = 6607.052377 Mpc
z = 1100: luminosity distance = 14993244.72 Mpc
```

## Functions

Every function takes a pointer to a model, `*Cosmology[T]`. `T` is `float32` or `float64`. Most functions return the value and an `error`. `HubbleDistance` and `HubbleTime` return only the value. The examples below use this model, made as in the first quick start program:

```go
c, _ := cosmo.Flat(70.0, 0.3, cosmo.Lambda[float64](), cosmo.NoRadiation[float64]())
```

Units: `h0` in km/s/Mpc, distances in Mpc, times in Gyr, densities in kg/m^3, angular scales in kpc/arcmin.

| Function | What it gives |
| --- | --- |
| [`CriticalDensity`](#criticaldensity) | Tells you how much mass in each cubic metre makes the universe exactly flat, at a redshift. |
| [`DarkEnergyDensityScale`](#darkenergydensityscale) | Tells you how much the dark energy density changed since today, at a redshift. |
| [`DarkEnergyW`](#darkenergyw) | Tells you the pressure ratio of dark energy at a redshift. |
| [`OmegaCurvature`](#omegacurvature) | Tells you what share of the total density comes from the bend of space at a redshift. |
| [`OmegaDarkEnergy`](#omegadarkenergy) | Tells you what share of the total density is dark energy at a redshift. |
| [`OmegaMatter`](#omegamatter) | Tells you what share of the total density is matter at a redshift. |
| [`OmegaNeutrino`](#omeganeutrino) | Tells you what share of the total density is neutrinos at a redshift. |
| [`OmegaPhoton`](#omegaphoton) | Tells you what share of the total density is light from the cosmic microwave background at a redshift. |
| [`AngularDiameterDistance`](#angulardiameterdistance) | Tells you the distance that links the size of an object to the angle it covers in the sky. |
| [`ComovingDistance`](#comovingdistance) | Tells you how far away an object is today, along the line of sight, when you know its redshift. |
| [`LuminosityDistance`](#luminositydistance) | Tells you the distance that links how bright an object looks to how bright it really is. |
| [`EFunction`](#efunction) | Tells you how fast the universe expands at a redshift, compared with now. |
| [`HubbleParameter`](#hubbleparameter) | Tells you how fast space expands at a redshift, in km/s for each Mpc of distance. |
| [`InvEFunction`](#invefunction) | Tells you the inverse of the expansion ratio at a redshift. |
| [`RedshiftAtComovingDistance`](#redshiftatcomovingdistance) | Tells you the redshift of an object, when you know its comoving distance. |
| [`RedshiftAtDistanceModulus`](#redshiftatdistancemodulus) | Tells you the redshift of an object, when you know its distance modulus. |
| [`RedshiftAtLuminosityDistance`](#redshiftatluminositydistance) | Tells you the redshift of an object, when you know its luminosity distance. |
| [`RedshiftAtAge`](#redshiftatage) | Tells you the redshift at which the universe had a given age. |
| [`RedshiftAtLookbackTime`](#redshiftatlookbacktime) | Tells you the redshift of an object, when you know how long ago its light left. |
| [`ComovingKpcPerArcmin`](#comovingkpcperarcmin) | Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, measured as today. |
| [`DistanceModulus`](#distancemodulus) | Tells you the difference between how bright an object looks and how bright it really is, in magnitudes. |
| [`ProperKpcPerArcmin`](#properkpcperarcmin) | Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object was when its light left. |
| [`Age`](#age) | Tells you how old the universe was when the light of an object left it. |
| [`HubbleTime`](#hubbletime) | Tells you the basic time scale of the model: one divided by the Hubble constant. |
| [`LookbackTime`](#lookbacktime) | Tells you how long ago the light of an object left it, when you know its redshift. |
| [`AngularDiameterDistanceBetween`](#angulardiameterdistancebetween) | Tells you the distance that links size and angle for an object at `z2` seen from an observer at `z1`. |
| [`ComovingDistanceBetween`](#comovingdistancebetween) | Tells you how far apart two objects are along the line of sight, when you know both redshifts. |
| [`HubbleDistance`](#hubbledistance) | Tells you the basic length scale of the model: the speed of light divided by the Hubble constant. |
| [`TransverseComovingDistance`](#transversecomovingdistance) | Tells you the distance to use to convert an angle on the sky into a length across the line of sight, today. |
| [`ComovingVolume`](#comovingvolume) | Tells you how much space lies inside a shell around us, up to a redshift, over the whole sky. |
| [`DifferentialComovingVolume`](#differentialcomovingvolume) | Tells you how much space lies in a thin slice of redshift, in one patch of sky. |
| [`Flat`](#flat) | Makes a model. |
| [`NewCosmology`](#newcosmology) | Makes a model. |
| [`NewRadiation`](#newradiation) | Makes a model. |

### Make a model

### `Flat`

- **In plain words:** Makes a model of a flat universe. Use it first, before any other function. You give the expansion rate and the matter share, and it works out the dark energy share.
- **Call:** `func Flat[T Float](h0, om0 T, de DarkEnergy[T], rad Radiation[T]) (Cosmology[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `h0` | `T` | km/s/Mpc | the Hubble constant | finite, above 0 |
| `om0` | `T` | none | the matter share of the density today | finite, at least 0; with the radiation share at most 1 |
| `de` | `DarkEnergy[T]` | none | the dark energy: `Lambda[T]()`, `ConstantW(w)` or `W0Wa(w0, wa)` | `w`, `w0` and `wa` are finite |
| `rad` | `Radiation[T]` | none | the light and neutrinos: `NewRadiation(tCMB0, nEff)` or `NoRadiation[T]()` | see `NewRadiation` |

- **Result:** a `Cosmology[T]` value and an error. Pass `&c` to the other functions.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): an input is outside its range, or `om0` plus the radiation share is above 1, or the radiation density does not fit in the number type. The field `Name` names the input. Correct that input.

- **Example:**

```go
c, err := cosmo.Flat(70.0, 0.3, cosmo.Lambda[float64](), cosmo.NoRadiation[float64]())
fmt.Println(c.H0(), c.Om0(), c.Ode0(), c.IsFlat(), err)
```

```text
70 0.3 0.7 true <nil>
```

- **Method:** It checks each input and sets the dark energy share to one minus the other shares.

### `NewCosmology`

- **In plain words:** Makes a model of an open, closed or flat universe. Use it when you want to give the dark energy share yourself.
- **Call:** `func NewCosmology[T Float](h0, om0, ode0 T, de DarkEnergy[T], rad Radiation[T]) (Cosmology[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `h0` | `T` | km/s/Mpc | the Hubble constant | finite, above 0 |
| `om0` | `T` | none | the matter share today | finite, at least 0 |
| `ode0` | `T` | none | the dark energy share today | finite, at least 0 |
| `de`, `rad` | as in `Flat` | none | the dark energy and the radiation | as in `Flat` |

- **Result:** a `Cosmology[T]` value and an error. Its curvature share is one minus all other shares.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): an input is outside its range, or the radiation density does not fit in the number type. Correct the input that `Name` gives.

- **Example:**

```go
c, err := cosmo.NewCosmology(70.0, 0.3, 0.6, cosmo.Lambda[float64](), cosmo.NoRadiation[float64]())
fmt.Printf("%.2f %v %v\n", c.Ok0(), c.IsFlat(), err)
```

```text
0.10 false <nil>
```

- **Method:** It checks each input and derives the curvature share.

### `NewRadiation`

- **In plain words:** Packs the light and neutrino settings of a model. Use it as the last input of `Flat` or `NewCosmology`. `NoRadiation` gives a model with no light and no neutrinos.
- **Call:** `func NewRadiation[T Float](tCMB0, nEff T) Radiation[T]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tCMB0` | `T` | K | the temperature of the cosmic microwave background today | use 2.725 for our universe; `Flat` and `NewCosmology` check it |
| `nEff` | `T` | none | the number of neutrino kinds | use 3.046 for our universe; `Flat` and `NewCosmology` check it |

- **Result:** a `Radiation[T]` value with the fields `TCMB0` and `NEff`.
- **Errors:**

- None. This function does not fail. `Flat` and `NewCosmology` check the values.

- **Example:**

```go
r := cosmo.NewRadiation(2.725, 3.046)
fmt.Println(r.TCMB0, r.NEff)
```

```text
2.725 3.046
```

- **Method:** It stores the two numbers.

### `Lambda`, `ConstantW` and `W0Wa`

- **In plain words:** Choose the dark energy of a model. `Lambda` keeps it constant. `ConstantW` gives it a fixed pressure ratio `w`. `W0Wa` lets `w` change with time.
- **Call:** `func Lambda[T Float]() DarkEnergy[T]`, `func ConstantW[T Float](w T) DarkEnergy[T]` and `func W0Wa[T Float](w0, wa T) DarkEnergy[T]`
- **Inputs:** `w`, `w0` and `wa` have type `T` and no unit. They must be finite. `Flat` and `NewCosmology` check them.
- **Result:** a `DarkEnergy[T]` value. The field `Kind` is `DarkEnergyLambda`, `DarkEnergyConstantW` or `DarkEnergyW0Wa`.
- **Errors:**

- None. These functions do not fail.

- **Example:**

```go
de := cosmo.ConstantW(-0.9)
fmt.Println(de.Kind, de.W)
```

```text
ConstantW -0.9
```

- **Method:** They store the kind and the numbers.

### Use a model

### `CriticalDensity`

- **In plain words:** Tells you how much mass in each cubic metre makes the universe exactly flat, at a redshift. Use it to turn density fractions into real densities.
- **Call:** `func CriticalDensity[T Float](c *Cosmology[T], z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `z` | `T` | none | the redshift | finite, at least 0 |

- **Result:** type `T` (`float64` or `float32`). The critical density in kg/m^3.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `z` is not finite or is below 0. Give finite redshifts in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.

- **Example:**

```go
v, err := cosmo.CriticalDensity(&c, 1)
fmt.Printf("%.6f %v\n", v, err)
```

```text
0.000000 <nil>
```

- **Method:** It computes three times the square of the Hubble parameter, divided by eight pi times the gravity constant.

### `DarkEnergyDensityScale`

- **In plain words:** Tells you how much the dark energy density changed since today, at a redshift. Use it to compare dark energy models.
- **Call:** `func DarkEnergyDensityScale[T Float](c *Cosmology[T], z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `z` | `T` | none | the redshift | finite, at least 0 |

- **Result:** type `T` (`float64` or `float32`). A number with no unit. It is 1 at redshift 0, and always 1 for a cosmological constant.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `z` is not finite or is below 0. Give finite redshifts in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): the result does not fit in the number type. Change the redshift or the model.

- **Example:**

```go
v, err := cosmo.DarkEnergyDensityScale(&c, 1)
fmt.Printf("%.6f %v\n", v, err)
```

```text
1.000000 <nil>
```

- **Method:** It uses the closed formula of the dark energy model of `c`.

### `DarkEnergyW`

- **In plain words:** Tells you the pressure ratio of dark energy at a redshift. This ratio is called `w`. Use it to see how a dark energy model changes with time.
- **Call:** `func DarkEnergyW[T Float](c *Cosmology[T], z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `z` | `T` | none | the redshift | finite, at least 0 |

- **Result:** type `T` (`float64` or `float32`). The value of `w`, with no unit. It is -1 for a cosmological constant.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `z` is not finite or is below 0. Give finite redshifts in the range.

- **Example:**

```go
v, err := cosmo.DarkEnergyW(&c, 1)
fmt.Printf("%.6f %v\n", v, err)
```

```text
-1.000000 <nil>
```

- **Method:** It evaluates the `w` rule of the dark energy model of `c`.

### `OmegaCurvature`

- **In plain words:** Tells you what share of the total density comes from the bend of space at a redshift. It is 0 for a flat universe.
- **Call:** `func OmegaCurvature[T Float](c *Cosmology[T], z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `z` | `T` | none | the redshift | finite, at least 0 |

- **Result:** type `T` (`float64` or `float32`). A fraction with no unit. It is above 0 for an open model and below 0 for a closed model.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `z` is not finite or is below 0. Give finite redshifts in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): the total density is not above 0 at this `z`. Change the redshift or the model.

- **Example:**

```go
v, err := cosmo.OmegaCurvature(&c, 1)
fmt.Printf("%.6f %v\n", v, err)
```

```text
0.000000 <nil>
```

- **Method:** It scales the curvature term to this redshift and divides by the total.

### `OmegaDarkEnergy`

- **In plain words:** Tells you what share of the total density is dark energy at a redshift. Use it to see when dark energy began to matter.
- **Call:** `func OmegaDarkEnergy[T Float](c *Cosmology[T], z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `z` | `T` | none | the redshift | finite, at least 0 |

- **Result:** type `T` (`float64` or `float32`). A fraction with no unit.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `z` is not finite or is below 0. Give finite redshifts in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): the total density is not above 0 at this `z`. Change the redshift or the model.

- **Example:**

```go
v, err := cosmo.OmegaDarkEnergy(&c, 1)
fmt.Printf("%.6f %v\n", v, err)
```

```text
0.225806 <nil>
```

- **Method:** It scales the dark energy density to this redshift and divides by the total.

### `OmegaMatter`

- **In plain words:** Tells you what share of the total density is matter at a redshift. Use it to see when matter ruled the universe.
- **Call:** `func OmegaMatter[T Float](c *Cosmology[T], z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `z` | `T` | none | the redshift | finite, at least 0 |

- **Result:** type `T` (`float64` or `float32`). A fraction with no unit.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `z` is not finite or is below 0. Give finite redshifts in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): the total density is not above 0 at this `z`. Change the redshift or the model.

- **Example:**

```go
v, err := cosmo.OmegaMatter(&c, 1)
fmt.Printf("%.6f %v\n", v, err)
```

```text
0.774194 <nil>
```

- **Method:** It scales the matter density of today to this redshift and divides by the total.

### `OmegaNeutrino`

- **In plain words:** Tells you what share of the total density is neutrinos at a redshift. Neutrinos are very light particles. Use it for the early universe.
- **Call:** `func OmegaNeutrino[T Float](c *Cosmology[T], z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `z` | `T` | none | the redshift | finite, at least 0 |

- **Result:** type `T` (`float64` or `float32`). A fraction with no unit. It is 0 for a model with no radiation.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `z` is not finite or is below 0. Give finite redshifts in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): the total density is not above 0 at this `z`. Change the redshift or the model.

- **Example:**

```go
v, err := cosmo.OmegaNeutrino(&c, 1)
fmt.Printf("%.6f %v\n", v, err)
```

```text
0.000000 <nil>
```

- **Method:** It scales the neutrino density to this redshift and divides by the total.

### `OmegaPhoton`

- **In plain words:** Tells you what share of the total density is light from the cosmic microwave background at a redshift. Use it for the early universe.
- **Call:** `func OmegaPhoton[T Float](c *Cosmology[T], z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `z` | `T` | none | the redshift | finite, at least 0 |

- **Result:** type `T` (`float64` or `float32`). A fraction with no unit. It is 0 for a model with no radiation.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `z` is not finite or is below 0. Give finite redshifts in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): the total density is not above 0 at this `z`. Change the redshift or the model.

- **Example:**

```go
v, err := cosmo.OmegaPhoton(&c, 1)
fmt.Printf("%.6f %v\n", v, err)
```

```text
0.000000 <nil>
```

- **Method:** It scales the photon density to this redshift and divides by the total.

### `AngularDiameterDistance`

- **In plain words:** Tells you the distance that links the size of an object to the angle it covers in the sky. Use it to find the real size of a galaxy or a cluster.
- **Call:** `func AngularDiameterDistance[T Float](c *Cosmology[T], z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `z` | `T` | none | the redshift | finite, at least 0 |

- **Result:** type `T` (`float64` or `float32`). The angular diameter distance in Mpc.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `z` is not finite or is below 0. Give finite redshifts in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.
- `*NoConvergenceError` (`errors.Is(err, cosmo.ErrNoConvergence)`): the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```go
v, err := cosmo.AngularDiameterDistance(&c, 1)
fmt.Printf("%.6f %v\n", v, err)
```

```text
1651.914403 <nil>
```

- **Method:** It divides the transverse comoving distance by one plus `z`.

### `ComovingDistance`

- **In plain words:** Tells you how far away an object is today, along the line of sight, when you know its redshift. Use it for maps of galaxies.
- **Call:** `func ComovingDistance[T Float](c *Cosmology[T], z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `z` | `T` | none | the redshift | finite, at least 0 |

- **Result:** type `T` (`float64` or `float32`). The comoving distance in Mpc.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `z` is not finite or is below 0. Give finite redshifts in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.
- `*NoConvergenceError` (`errors.Is(err, cosmo.ErrNoConvergence)`): the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```go
v, err := cosmo.ComovingDistance(&c, 1)
fmt.Printf("%.6f %v\n", v, err)
```

```text
3303.828806 <nil>
```

- **Method:** It integrates the inverse expansion ratio from redshift 0 to `z` with a fixed Gauss rule.

### `LuminosityDistance`

- **In plain words:** Tells you the distance that links how bright an object looks to how bright it really is. Use it for supernovae and other standard candles.
- **Call:** `func LuminosityDistance[T Float](c *Cosmology[T], z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `z` | `T` | none | the redshift | finite, at least 0 |

- **Result:** type `T` (`float64` or `float32`). The luminosity distance in Mpc.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `z` is not finite or is below 0. Give finite redshifts in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.
- `*NoConvergenceError` (`errors.Is(err, cosmo.ErrNoConvergence)`): the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```go
v, err := cosmo.LuminosityDistance(&c, 1)
fmt.Printf("%.6f %v\n", v, err)
```

```text
6607.657612 <nil>
```

- **Method:** It multiplies the transverse comoving distance by one plus `z`.

### `EFunction`

- **In plain words:** Tells you how fast the universe expands at a redshift, compared with now. Use it when you need the expansion rate as a plain ratio.
- **Call:** `func EFunction[T Float](c *Cosmology[T], z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `z` | `T` | none | the redshift | finite, at least 0 |

- **Result:** type `T` (`float64` or `float32`). A number with no unit. It is 1 at redshift 0 and grows with `z`.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `z` is not finite or is below 0. Give finite redshifts in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.

- **Example:**

```go
v, err := cosmo.EFunction(&c, 1)
fmt.Printf("%.6f %v\n", v, err)
```

```text
1.760682 <nil>
```

- **Method:** It adds the matter, radiation, curvature and dark energy terms and takes the square root.

### `HubbleParameter`

- **In plain words:** Tells you how fast space expands at a redshift, in km/s for each Mpc of distance. Use it when you need the real expansion rate, not a ratio.
- **Call:** `func HubbleParameter[T Float](c *Cosmology[T], z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `z` | `T` | none | the redshift | finite, at least 0 |

- **Result:** type `T` (`float64` or `float32`). The Hubble parameter in km/s/Mpc.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `z` is not finite or is below 0. Give finite redshifts in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.

- **Example:**

```go
v, err := cosmo.HubbleParameter(&c, 1)
fmt.Printf("%.6f %v\n", v, err)
```

```text
123.247718 <nil>
```

- **Method:** It multiplies the Hubble constant of the model by `EFunction`.

### `InvEFunction`

- **In plain words:** Tells you the inverse of the expansion ratio at a redshift. Use it when you build your own distance or time integral.
- **Call:** `func InvEFunction[T Float](c *Cosmology[T], z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `z` | `T` | none | the redshift | finite, at least 0 |

- **Result:** type `T` (`float64` or `float32`). A number with no unit. It is 1 at redshift 0 and falls with `z`.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `z` is not finite or is below 0. Give finite redshifts in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.

- **Example:**

```go
v, err := cosmo.InvEFunction(&c, 1)
fmt.Printf("%.6f %v\n", v, err)
```

```text
0.567962 <nil>
```

- **Method:** It computes one divided by `EFunction`.

### `RedshiftAtComovingDistance`

- **In plain words:** Tells you the redshift of an object, when you know its comoving distance. Use it to turn a map position into a redshift.
- **Call:** `func RedshiftAtComovingDistance[T Float](c *Cosmology[T], value T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `value` | `T` | Mpc | the comoving distance to find | finite, at least 0 |

- **Result:** type `T` (`float64` or `float32`). The redshift, no unit.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `value` is not finite or is below 0. Give a value in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): the target is below the value at redshift 0, or above the value at the search limit. Choose a target inside the range of the model.
- `*NoConvergenceError` (`errors.Is(err, cosmo.ErrNoConvergence)`): the search does not finish in 200 steps. Choose another target or another model.

- **Example:**

```go
v, err := cosmo.RedshiftAtComovingDistance(&c, 3000)
fmt.Printf("%.6f %v\n", v, err)
```

```text
0.879440 <nil>
```

- **Method:** It searches for the redshift with a bracket and bisection on `ComovingDistance`.

### `RedshiftAtDistanceModulus`

- **In plain words:** Tells you the redshift of an object, when you know its distance modulus. Use it for supernova magnitudes.
- **Call:** `func RedshiftAtDistanceModulus[T Float](c *Cosmology[T], value T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `value` | `T` | magnitudes | the distance modulus to find | finite |

- **Result:** type `T` (`float64` or `float32`). The redshift, no unit.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `value` is not finite. Give a value in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): the target is below the value at redshift 0, or above the value at the search limit. Choose a target inside the range of the model.
- `*NoConvergenceError` (`errors.Is(err, cosmo.ErrNoConvergence)`): the search does not finish in 200 steps. Choose another target or another model.

- **Example:**

```go
v, err := cosmo.RedshiftAtDistanceModulus(&c, 44)
fmt.Printf("%.6f %v\n", v, err)
```

```text
0.963339 <nil>
```

- **Method:** It turns the modulus into a luminosity distance and searches for the redshift.

### `RedshiftAtLuminosityDistance`

- **In plain words:** Tells you the redshift of an object, when you know its luminosity distance. Use it when you measure how bright a standard candle is.
- **Call:** `func RedshiftAtLuminosityDistance[T Float](c *Cosmology[T], value T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `value` | `T` | Mpc | the luminosity distance to find | finite, at least 0 |

- **Result:** type `T` (`float64` or `float32`). The redshift, no unit.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `value` is not finite or is below 0. Give a value in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): the target is below the value at redshift 0, or above the value at the search limit. Choose a target inside the range of the model.
- `*NoConvergenceError` (`errors.Is(err, cosmo.ErrNoConvergence)`): the search does not finish in 200 steps. Choose another target or another model.

- **Example:**

```go
v, err := cosmo.RedshiftAtLuminosityDistance(&c, 6000)
fmt.Printf("%.6f %v\n", v, err)
```

```text
0.924888 <nil>
```

- **Method:** It searches for the redshift with a bracket and bisection on `LuminosityDistance`.

### `RedshiftAtAge`

- **In plain words:** Tells you the redshift at which the universe had a given age. Use it to ask what redshift matches a time after the start.
- **Call:** `func RedshiftAtAge[T Float](c *Cosmology[T], value T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `value` | `T` | Gyr | the age of the universe to find | finite, above 0 |

- **Result:** type `T` (`float64` or `float32`). The redshift, no unit.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `value` is not finite or is not above 0. Give a value in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): the target is below the value at redshift 0, or above the value at the search limit. Choose a target inside the range of the model.
- `*NoConvergenceError` (`errors.Is(err, cosmo.ErrNoConvergence)`): the search does not finish in 200 steps. Choose another target or another model.

- **Example:**

```go
v, err := cosmo.RedshiftAtAge(&c, 5)
fmt.Printf("%.6f %v\n", v, err)
```

```text
1.211454 <nil>
```

- **Method:** It searches for the redshift with a bracket and bisection on `Age`.

### `RedshiftAtLookbackTime`

- **In plain words:** Tells you the redshift of an object, when you know how long ago its light left. Use it to turn a time into a redshift.
- **Call:** `func RedshiftAtLookbackTime[T Float](c *Cosmology[T], value T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `value` | `T` | Gyr | the lookback time to find | finite, at least 0 |

- **Result:** type `T` (`float64` or `float32`). The redshift, no unit.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `value` is not finite or is below 0. Give a value in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): the target is below the value at redshift 0, or above the value at the search limit. Choose a target inside the range of the model.
- `*NoConvergenceError` (`errors.Is(err, cosmo.ErrNoConvergence)`): the search does not finish in 200 steps. Choose another target or another model.

- **Example:**

```go
v, err := cosmo.RedshiftAtLookbackTime(&c, 5)
fmt.Printf("%.6f %v\n", v, err)
```

```text
0.494310 <nil>
```

- **Method:** It searches for the redshift with a bracket and bisection on `LookbackTime`.

### `ComovingKpcPerArcmin`

- **In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, measured as today. Use it for maps in comoving units.
- **Call:** `func ComovingKpcPerArcmin[T Float](c *Cosmology[T], z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `z` | `T` | none | the redshift | finite, at least 0 |

- **Result:** type `T` (`float64` or `float32`). A length in comoving kpc for each arcminute.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `z` is not finite or is below 0. Give finite redshifts in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.
- `*NoConvergenceError` (`errors.Is(err, cosmo.ErrNoConvergence)`): the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```go
v, err := cosmo.ComovingKpcPerArcmin(&c, 1)
fmt.Printf("%.6f %v\n", v, err)
```

```text
961.044843 <nil>
```

- **Method:** It multiplies the transverse comoving distance by the angle of one arcminute.

### `DistanceModulus`

- **In plain words:** Tells you the difference between how bright an object looks and how bright it really is, in magnitudes. Use it to compare supernova data with a model.
- **Call:** `func DistanceModulus[T Float](c *Cosmology[T], z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `z` | `T` | none | the redshift | finite, at least 0 |

- **Result:** type `T` (`float64` or `float32`). The distance modulus in magnitudes.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `z` is not finite or is below 0. Give finite redshifts in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): the luminosity distance is 0, which happens at `z` = 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.
- `*NoConvergenceError` (`errors.Is(err, cosmo.ErrNoConvergence)`): the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```go
v, err := cosmo.DistanceModulus(&c, 1)
fmt.Printf("%.6f %v\n", v, err)
```

```text
44.100238 <nil>
```

- **Method:** It takes five times the base-10 logarithm of the luminosity distance in Mpc and adds 25.

### `ProperKpcPerArcmin`

- **In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object was when its light left. Use it to turn an angle on an image into a real size.
- **Call:** `func ProperKpcPerArcmin[T Float](c *Cosmology[T], z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `z` | `T` | none | the redshift | finite, at least 0 |

- **Result:** type `T` (`float64` or `float32`). A length in kpc for each arcminute, at the time of emission.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `z` is not finite or is below 0. Give finite redshifts in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.
- `*NoConvergenceError` (`errors.Is(err, cosmo.ErrNoConvergence)`): the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```go
v, err := cosmo.ProperKpcPerArcmin(&c, 1)
fmt.Printf("%.6f %v\n", v, err)
```

```text
480.522422 <nil>
```

- **Method:** It multiplies the angular diameter distance by the angle of one arcminute.

### `Age`

- **In plain words:** Tells you how old the universe was when the light of an object left it. Use it to date events in the history of the universe.
- **Call:** `func Age[T Float](c *Cosmology[T], z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `z` | `T` | none | the redshift | finite, at least 0 |

- **Result:** type `T` (`float64` or `float32`). The age in Gyr.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `z` is not finite or is below 0. Give finite redshifts in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.
- `*NoConvergenceError` (`errors.Is(err, cosmo.ErrNoConvergence)`): the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```go
v, err := cosmo.Age(&c, 1)
fmt.Printf("%.6f %v\n", v, err)
```

```text
5.751647 <nil>
```

- **Method:** It integrates the time step of the expansion from redshift `z` to the earliest time.

### `HubbleTime`

- **In plain words:** Tells you the basic time scale of the model: one divided by the Hubble constant. It is about the age of the universe.
- **Call:** `func HubbleTime[T Float](c *Cosmology[T]) T`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |

- **Result:** type `T` (`float64` or `float32`). The Hubble time in Gyr (one Gyr is one billion years). This function gives no error value.
- **Errors:**

- None. This function does not fail.

- **Example:**

```go
v := cosmo.HubbleTime(&c)
fmt.Printf("%.6f\n", v)
```

```text
13.968460
```

- **Method:** It divides a fixed constant by the Hubble constant.

### `LookbackTime`

- **In plain words:** Tells you how long ago the light of an object left it, when you know its redshift. Use it to say how old the light is.
- **Call:** `func LookbackTime[T Float](c *Cosmology[T], z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `z` | `T` | none | the redshift | finite, at least 0 |

- **Result:** type `T` (`float64` or `float32`). The lookback time in Gyr.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `z` is not finite or is below 0. Give finite redshifts in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.
- `*NoConvergenceError` (`errors.Is(err, cosmo.ErrNoConvergence)`): the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```go
v, err := cosmo.LookbackTime(&c, 1)
fmt.Printf("%.6f %v\n", v, err)
```

```text
7.715337 <nil>
```

- **Method:** It integrates the time step of the expansion from redshift 0 to `z`.

### `AngularDiameterDistanceBetween`

- **In plain words:** Tells you the distance that links size and angle for an object at `z2` seen from an observer at `z1`. Use it for gravitational lenses.
- **Call:** `func AngularDiameterDistanceBetween[T Float](c *Cosmology[T], z1, z2 T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `z1` | `T` | none | the first redshift | finite, at least 0 |
| `z2` | `T` | none | the second redshift | finite, at least `z1` |

- **Result:** type `T` (`float64` or `float32`). The angular diameter distance in Mpc.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`. Give finite redshifts in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.
- `*NoConvergenceError` (`errors.Is(err, cosmo.ErrNoConvergence)`): the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```go
v, err := cosmo.AngularDiameterDistanceBetween(&c, 1, 2)
fmt.Printf("%.6f %v\n", v, err)
```

```text
625.344423 <nil>
```

- **Method:** It bends the comoving distance between the two redshifts by the curvature and divides by one plus `z2`.

### `ComovingDistanceBetween`

- **In plain words:** Tells you how far apart two objects are along the line of sight, when you know both redshifts.
- **Call:** `func ComovingDistanceBetween[T Float](c *Cosmology[T], z1, z2 T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `z1` | `T` | none | the first redshift | finite, at least 0 |
| `z2` | `T` | none | the second redshift | finite, at least `z1` |

- **Result:** type `T` (`float64` or `float32`). The comoving distance between the two redshifts in Mpc.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`. Give finite redshifts in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.
- `*NoConvergenceError` (`errors.Is(err, cosmo.ErrNoConvergence)`): the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```go
v, err := cosmo.ComovingDistanceBetween(&c, 1, 2)
fmt.Printf("%.6f %v\n", v, err)
```

```text
1876.033269 <nil>
```

- **Method:** It integrates the inverse expansion ratio from `z1` to `z2`.

### `HubbleDistance`

- **In plain words:** Tells you the basic length scale of the model: the speed of light divided by the Hubble constant. Use it as a quick scale for distances.
- **Call:** `func HubbleDistance[T Float](c *Cosmology[T]) T`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |

- **Result:** type `T` (`float64` or `float32`). The Hubble distance in Mpc. This function gives no error value.
- **Errors:**

- None. This function does not fail.

- **Example:**

```go
v := cosmo.HubbleDistance(&c)
fmt.Printf("%.6f\n", v)
```

```text
4282.749400
```

- **Method:** It divides the speed of light by the Hubble constant.

### `TransverseComovingDistance`

- **In plain words:** Tells you the distance to use to convert an angle on the sky into a length across the line of sight, today. It differs from the line-of-sight distance only in a curved universe.
- **Call:** `func TransverseComovingDistance[T Float](c *Cosmology[T], z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `z` | `T` | none | the redshift | finite, at least 0 |

- **Result:** type `T` (`float64` or `float32`). The transverse comoving distance in Mpc.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `z` is not finite or is below 0. Give finite redshifts in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.
- `*NoConvergenceError` (`errors.Is(err, cosmo.ErrNoConvergence)`): the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```go
v, err := cosmo.TransverseComovingDistance(&c, 1)
fmt.Printf("%.6f %v\n", v, err)
```

```text
3303.828806 <nil>
```

- **Method:** It takes the comoving distance and bends it by the curvature of the model.

### `ComovingVolume`

- **In plain words:** Tells you how much space lies inside a shell around us, up to a redshift, over the whole sky. Use it to count how many galaxies a survey can hold.
- **Call:** `func ComovingVolume[T Float](c *Cosmology[T], z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `z` | `T` | none | the redshift | finite, at least 0 |

- **Result:** type `T` (`float64` or `float32`). The comoving volume in Mpc^3.
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `z` is not finite or is below 0. Give finite redshifts in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.
- `*NoConvergenceError` (`errors.Is(err, cosmo.ErrNoConvergence)`): the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```go
v, err := cosmo.ComovingVolume(&c, 1)
fmt.Printf("%.6f %v\n", v, err)
```

```text
151057125320.619354 <nil>
```

- **Method:** It uses the volume of a sphere in flat space and the curved-space form for an open or closed model.

### `DifferentialComovingVolume`

- **In plain words:** Tells you how much space lies in a thin slice of redshift, in one patch of sky. Use it to predict how many objects a survey sees at each redshift.
- **Call:** `func DifferentialComovingVolume[T Float](c *Cosmology[T], z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `*Cosmology[T]` | none | the model of the universe | made with `Flat` or `NewCosmology`; checked when made |
| `z` | `T` | none | the redshift | finite, at least 0 |

- **Result:** type `T` (`float64` or `float32`). The volume in Mpc^3 for each unit of redshift and each steradian (a steradian is a unit of sky area).
- **Errors:**

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): `z` is not finite or is below 0. Give finite redshifts in the range.
- `*NoValueError` (`errors.Is(err, cosmo.ErrNoValue)`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Change the redshift or the model.
- `*NoConvergenceError` (`errors.Is(err, cosmo.ErrNoConvergence)`): the integral does not reach its stop rule. Change the model or the redshift.

- **Example:**

```go
v, err := cosmo.DifferentialComovingVolume(&c, 1)
fmt.Printf("%.6f %v\n", v, err)
```

```text
26550755712.253189 <nil>
```

- **Method:** It multiplies the square of the transverse distance by the Hubble distance and the inverse expansion ratio.

### Settings and config text

`DefaultSettings()` gives the settings record of the Rust crate. Change a field, call
`ApplyYAML` (the section `cosmo:` of a `.yml` text) or `ApplyEnvText` (`RICEMATH_COSMO_*` lines), or
read a file or the environment yourself with `SettingsFromFile(path)` and `SettingsFromEnv()`.
The package reads nothing when it starts. A text error is a `*ConfigError` with `Kind`, `Line` and
the byte range `Start`, `End`. `ComovingDistanceWith(&s, z)` and the other `...With` functions
use the settings; `s.Fingerprint()` equals the Rust value for the same settings.

The C header names these operations differently. Go uses slices for counts and indexed
keys, methods for settings, and the suffix `With` for calculations with settings.

| C header name (without `rm_cosmo_`) | Go call |
| --- | --- |
| `set_count` | `len(CosmologySetKeys())` |
| `set_key` | `CosmologySetKeys()[index]` |
| `set_params` | `CosmologyFromSet (after LookupCosmologySet; pass the set Radiation when requested)` |
| `set_values_of` | `LookupCosmologySet` |
| `settings_age` | `AgeWith` |
| `settings_angular_diameter_distance` | `AngularDiameterDistanceWith` |
| `settings_apply_yaml` | `Settings.ApplyYAML` |
| `settings_comoving_distance` | `ComovingDistanceWith` |
| `settings_default` | `DefaultSettings` |
| `settings_distance_modulus` | `DistanceModulusWith` |
| `settings_fingerprint` | `Settings.Fingerprint` |
| `settings_get` | `Settings.Get` |
| `settings_halo_concentration` | `HaloConcentrationWith` |
| `settings_halo_mass_msun` | `HaloMassMsunWith` |
| `settings_halo_multiplicity` | `HaloMultiplicityWith` |
| `settings_halo_radius_kpc` | `HaloRadiusKpcWith` |
| `settings_info_count` | `len(SettingsInfo())` |
| `settings_lookback_time` | `LookbackTimeWith` |
| `settings_luminosity_distance` | `LuminosityDistanceWith` |
| `settings_luminosity_erg_s` | `LuminosityErgSWith` |
| `settings_proper_kpc_per_arcsec` | `ProperKpcPerArcsecWith` |
| `settings_set` | `Settings.Set` |
| `settings_set_named` | `Settings.SetNamed` |
| `settings_set_with_sd` | `Settings.SetWithSD` |
| `settings_validate` | `Settings.Validate` |
| `settings_yaml` | `Settings.YAML` |

`Settings.SetWithSD(key, value, stdDev)` sets both numbers atomically. The key must
support an uncertainty; a failed value or standard deviation leaves the settings unchanged.
For `set_params`, call `LookupCosmologySet(key)`, then `CosmologyFromSet(set, nil)`
without radiation, or pass `&rad` when `rad, ok := set.Radiation()` reports `ok`.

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
input "h0": must be finite and greater than 0
```

## Number types

Each function takes the type parameter `T`. Use `float64` for the best accuracy. Use `float32` for less memory. The model and all inputs must have the same type. Go works out `T` from the model. The set of allowed types is `Float`.

```go
c32, _ := cosmo.Flat[float32](70, 0.3, cosmo.Lambda[float32](), cosmo.NoRadiation[float32]())
a, err := cosmo.Age(&c32, 1)
fmt.Printf("%.4f Gyr %v\n", a, err)
```

```text
5.7516 Gyr <nil>
```

A Go result can differ from the Rust result in the last bits. The Go functions follow the steps of the Rust code, but the maths functions of Go (`math.Exp`, `math.Log1p`, `math.Pow`) are not the same algorithms. Go also computes `float32` maths in `float64`. The Go results are within the test bounds. They are not bit-identical to the Rust results.

## Accuracy

The Go tests compare the package with a table of reference values. The reference values come from a computer algebra program that works with 60 digits. The tests replay 8,687 rows. Each result must be within the bound of its row. The bound is a small multiple of `eps * scale`. `eps` is the rounding step of the number type. `scale` is the size of the terms in the sum.

The largest error of the Rust core in the validation report is 51.04, in the unit `eps * scale`. The Go package keeps every result within the same bounds. The optional cgo package (see the technical notes) calls the C library. It gives the same bits as Rust for 7,825 of 8,405 values, and all its results are within the bounds. See the [validation report](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/validation-report.json).

Not in this language: omega_matter_u, omega_matter_propagate, omega_dark_energy_u, omega_dark_energy_propagate, omega_photon_u, omega_photon_propagate, omega_neutrino_u, omega_neutrino_propagate, omega_curvature_u, omega_curvature_propagate, critical_density_u, critical_density_propagate, dark_energy_density_scale_u, dark_energy_density_scale_propagate, dark_energy_w_u, dark_energy_w_propagate, growth_factor_u, growth_factor_propagate, growth_rate_u, growth_rate_propagate, comoving_distance_u, comoving_distance_propagate, luminosity_distance_u, luminosity_distance_propagate, angular_diameter_distance_u, angular_diameter_distance_propagate, e_function_u, e_function_propagate, inv_e_function_u, inv_e_function_propagate, hubble_parameter_u, hubble_parameter_propagate, redshift_at_comoving_distance_u, redshift_at_comoving_distance_propagate, redshift_at_luminosity_distance_u, redshift_at_luminosity_distance_propagate, redshift_at_distance_modulus_u, redshift_at_distance_modulus_propagate, proper_kpc_per_arcmin_u, proper_kpc_per_arcmin_propagate, comoving_kpc_per_arcmin_u, comoving_kpc_per_arcmin_propagate, lookback_time_u, lookback_time_propagate, age_u, age_propagate, redshift_at_lookback_time_u, redshift_at_lookback_time_propagate, redshift_at_age_u, redshift_at_age_propagate, distance_modulus_u, distance_modulus_propagate, transfer_eh98_u, transfer_eh98_propagate, transfer_eh98_nowiggle_u, transfer_eh98_nowiggle_propagate, transverse_comoving_distance_u, transverse_comoving_distance_propagate, particle_horizon_u, particle_horizon_propagate, comoving_volume_u, comoving_volume_propagate, differential_comoving_volume_u, differential_comoving_volume_propagate, angular_diameter_distance_between_propagate, angular_diameter_distance_between_u, comoving_distance_between_propagate, comoving_distance_between_u, comoving_volume_between_propagate, comoving_volume_between_u., power_spectrum_eh98_u, power_spectrum_eh98_propagate, sigma8_from_amplitude_u, sigma8_from_amplitude_propagate, amplitude_from_sigma8_u, amplitude_from_sigma8_propagate, sound_horizon_u, sound_horizon_propagate

Not in this language: proper_kpc_per_arcsec, lookback_time_between, survey_comoving_volume, luminosity_erg_s, flux_erg_s_cm2, band_luminosity_erg_s, virial_overdensity_bn98, halo_radius_kpc, halo_mass_msun, nfw_density_msun_kpc3, nfw_enclosed_mass_msun, nfw_circular_velocity_km_s, nfw_potential_km2_s2, nfw_convert_concentration, halo_concentration, halo_multiplicity

## Release notes

Each release of the Go package is a git tag of the form `go/vX.Y.Z`, for example `go/v0.1.2`. The version is the version of the Rust crate. The constant `cosmo.Version` holds it. Version 0 makes no promise of a stable API. The list below has what a Go user can see. The file [CHANGELOG.md](CHANGELOG.md) has the full list.

- 0.1.2: the package `cosmo` has the same 31 functions as the Rust crate, for `float32` and `float64`.
- 0.1.2: the package uses the standard library only. The optional cgo package `cosmo/cgo` calls the C library.

For all changes of the library, read the [full change log](https://github.com/ricemath/ricemath-cosmo/blob/main/CHANGELOG.d/_frame.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cosmo/issues).

## Technical notes

The Go package has nine parts, and all are done: package layout and `Float`, error types, dark energy and radiation and `Cosmology`, expansion rate and Hubble functions, the integrator and distances, times and volumes and angular scales, fixture replay tests, the five inverse functions, and a cgo package over the C library. The longer maintainer document is [docs/go.md](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/go.md).

- The Go steps of `tools/gate.sh` are `go build ./...`, `go vet ./...` and `CGO_ENABLED=1 go test -race -count=1 ./...`.
- The cross builds are for linux/arm64, darwin/arm64, windows/amd64, js/wasm and big-endian linux/s390x. Use `GOOS` and `GOARCH` with `go build ./...` in `go/`.
- The FMA rule: a product that feeds a sum is written `T(x*y) + z`, so no architecture fuses it into an FMA.
- The test in `go/pages_test.go` takes each Go example of this page, runs it, and compares its output with the block after it.

The cgo package: import `ricemath.com/cosmo/cgo` as `cosmocgo`. First run `cargo build --release -p ricemath-cosmo-capi` at the repository root. cgo and a C compiler link `target/release/libricemath_cosmo_capi.a` for exact Rust `float64` bits. Models and errors come from `cosmo`. All wrappers return `(float64, error)` and own their C error detail. With `CGO_ENABLED=0` only the package doc builds. Use pure Go by default and for `float32` or cross compilation. Choose cgo when exact Rust `float64` bits justify the C build requirements.

One run of `go test -run '^$' -bench . -benchtime 1x ./cgo/` from `go/` on an 11th Gen Intel Core i7-11850H, at z=1 for flat Lambda with radiation (single-iteration timings, for illustration):

| Benchmark | ns/op |
|---|---:|
| `BenchmarkLuminosityDistanceGo` | 3,813 |
| `BenchmarkLuminosityDistanceCgo` | 21,846 |
| `BenchmarkAgeGo` | 4,701 |
| `BenchmarkAgeCgo` | 14,792 |

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
