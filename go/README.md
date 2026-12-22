# ricemath-cosmo, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md <<cut 1485 chars by kit>>

`ricemath-cosmo` is a library that does the maths of the expanding universe. You give it a model of the universe and the redshift of a far object. It tells you how far away the object is, how old its light is and how big it looks. Astronome <<cut 244 chars by kit>>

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

Every function takes a pointer to a model, `*Cosmology[T]`. `T` is `float32` or `float64`. Most functions return the value and an `error`. `HubbleDistance` and `HubbleTime` return only the value. The examples below use this model, made as i <<cut 32 chars by kit>>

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

- `*InvalidInputError` (`errors.Is(err, cosmo.ErrInvalidInput)`): an input is outside its range, or `om0` plus the radiation share is above 1, or the radiation density does not fit in the number type. The field `Name` names the input. Corre <<cut 14 chars by kit>>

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
- **Inputs:** `w`, `w0` and `wa` have type `T` and no 
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 45855 bytes)
