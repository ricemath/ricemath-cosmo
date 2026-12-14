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
@@OUT@@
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
@@OUT@@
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
@@OUT@@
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
@@OUT@@
```

- **Method:** They store the kind and the numbers.
