# pyrmathcosmo

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cosmo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-cosmo/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-cosmo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cosmo/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cosmo/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cosmo/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cosmo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cosmo/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cosmo/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cosmo/blob/main/vb/README.md)

`ricemath-cosmo` is a library that does the maths of the expanding universe. You give it a model of the universe and the redshift of a far object. It tells you how far away the object is, how old its light is and how big it looks. Astronomers use it to plan sky surveys and to read their measurements. Students use it to learn how the universe grows. For example, a galaxy has a redshift of 1. The library tells you that its luminosity distance is about 6600 Mpc for a flat model with a Hubble constant of 70 and a matter share of 0.3. The answers are the same on every computer.

`pyrmathcosmo` is the Python package of this library. It calls the Rust crate [ricemath-cosmo](https://crates.io/crates/ricemath-cosmo), so you do not need to know Rust.

## Install

```sh
pip install pyrmathcosmo
```

The package needs Python 3.11 or newer.
There are wheels for these platforms:

- Linux: x86_64 and aarch64.
- macOS: x86_64 and aarch64.
- Windows: x64.

A wheel has no runtime dependency. Then import the package:

```python
import pyrmathcosmo as pc
```

Read the [install guide](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/python-notes.md). The [Python document](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/python.md) has the details of how the package loads its library.

### Platforms and packages

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows with Python 3.11 or later | abi3 wheel | On PyPI when a release is made |
| Any other platform with Rust (for example FreeBSD, riscv64 or ppc64le) | source package | Install with `pip install pyrmathcosmo`; if the registry does not have this version, build from source |
| Free-threaded Python 3.14t | free-threaded wheel | Install with `pip install pyrmathcosmo`; if the registry does not have this version, build from source |

## Quick start

First, a program that gets a result. H0 is in km/s/Mpc, the CMB temperature is in K, and the matter density and the neutrino count have no unit.

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
print(f"luminosity distance at z 1: {pc.luminosity_distance(model, 1.0):.6f} Mpc")
print(f"age at z 1: {pc.age(model, 1.0):.6f} Gyr")
print(f"redshift at age 5 Gyr: {pc.redshift_at_age(model, 5.0):.6f}")
```

Output:

```text
luminosity distance at z 1: 6811.538511 Mpc
age at z 1: 5.873639 Gyr
redshift at age 5 Gyr: 1.243731
```

Second, a program that shows an error. A redshift below 0 is not valid:

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31)
try:
    pc.age(model, -1.0)
except pc.InvalidInputError as error:
    print(f"{error.status_name}: {error.name}: {error.reason}")
```

Output:

```text
invalid_input: z: must be finite and at least 0
```

## Functions

Each function takes a `Cosmology` as its first input. Each function also has an `_f32` form (for example `age_f32`) that calculates in single precision. `z`, `z1` and `z2` are redshifts. Mpc is a megaparsec, and Gyr is one billion years. Each name in the index links to its section.

| Function | What it does |
| --- | --- |
| [`Cosmology.flat`](#cosmologyflat) | Makes a model of a flat universe. |
| [`Cosmology.curved`](#cosmologycurved) | Makes a model of an open, closed or flat universe. |
| [`model_values`](#model_values) | Tells you the checked numbers of a model. |
| [`e_function`](#e_function) | Tells you how fast the universe expands at a redshift, compared with now. |
| [`inv_e_function`](#inv_e_function) | Tells you the inverse of the expansion ratio at a redshift. |
| [`hubble_parameter`](#hubble_parameter) | Tells you how fast space expands at a redshift, in km/s for each Mpc of distance. |
| [`omega_matter`](#omega_matter) | Tells you what share of the total density is matter at a redshift. |
| [`omega_dark_energy`](#omega_dark_energy) | Tells you what share of the total density is dark energy at a redshift. |
| [`omega_photon`](#omega_photon) | Tells you what share of the total density is light from the cosmic microwave background at a redshift. |
| [`omega_neutrino`](#omega_neutrino) | Tells you what share of the total density is neutrinos at a redshift. |
| [`omega_curvature`](#omega_curvature) | Tells you what share of the total density comes from the bend of space at a redshift. |
| [`critical_density`](#critical_density) | Tells you how much mass in each cubic metre makes the universe exactly flat, at a redshift. |
| [`dark_energy_density_scale`](#dark_energy_density_scale) | Tells you how much the dark energy density changed since today, at a redshift. |
| [`dark_energy_w`](#dark_energy_w) | Tells you the pressure ratio of dark energy at a redshift. |
| [`hubble_distance`](#hubble_distance) | Tells you the basic length scale of the model: the speed of light divided by the Hubble constant. |
| [`comoving_distance`](#comoving_distance) | Tells you how far away an object is today, along the line of sight, when you know its redshift. |
| [`transverse_comoving_distance`](#transverse_comoving_distance) | Tells you the distance to use to convert an angle on the sky into a length across the line of sight, today. |
| [`luminosity_distance`](#luminosity_distance) | Tells you the distance that links how bright an object looks to how bright it really is. |
| [`angular_diameter_distance`](#angular_diameter_distance) | Tells you the distance that links the size of an object to the angle it covers in the sky. |
| [`comoving_distance_between`](#comoving_distance_between) | Tells you how far apart two objects are along the line of sight, when you know both redshifts. |
| [`angular_diameter_distance_between`](#angular_diameter_distance_between) | Tells you the distance that links size and angle for an object at `z2` seen from an observer at `z1`. |
| [`distance_modulus`](#distance_modulus) | Tells you the difference between how bright an object looks and how bright it really is, in magnitudes. |
| [`proper_kpc_per_arcmin`](#proper_kpc_per_arcmin) | Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object was when its light left. |
| [`comoving_kpc_per_arcmin`](#comoving_kpc_per_arcmin) | Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, measured as today. |
| [`comoving_volume`](#comoving_volume) | Tells you how much space lies inside a shell around us, up to a redshift, over the whole sky. |
| [`differential_comoving_volume`](#differential_comoving_volume) | Tells you how much space lies in a thin slice of redshift, in one patch of sky. |
| [`hubble_time`](#hubble_time) | Tells you the basic time scale of the model: one divided by the Hubble constant. |
| [`lookback_time`](#lookback_time) | Tells you how long ago the light of an object left it, when you know its redshift. |
| [`age`](#age) | Tells you how old the universe was when the light of an object left it. |
| [`redshift_at_comoving_distance`](#redshift_at_comoving_distance) | Tells you the redshift of an object, when you know its comoving distance. |
| [`redshift_at_luminosity_distance`](#redshift_at_luminosity_distance) | Tells you the redshift of an object, when you know its luminosity distance. |
| [`redshift_at_distance_modulus`](#redshift_at_distance_modulus) | Tells you the redshift of an object, when you know its distance modulus. |
| [`redshift_at_lookback_time`](#redshift_at_lookback_time) | Tells you the redshift of an object, when you know how long ago its light left. |
| [`redshift_at_age`](#redshift_at_age) | Tells you the redshift at which the universe had a given age. |

Every function needs a model of the universe, so the model functions come first. The dark energy is `Lambda()` (a constant), `ConstantW(w)` or `W0Wa(w0, wa)`. The radiation of the model comes from `t_cmb0` (K) and `n_eff` (a count). Use 2.725 and 3.046 for our universe.

### `Cosmology.flat`

- **In plain words:** Makes a model of a flat universe. Use it first, before any other function. You give the expansion rate and the matter share, and it works out the dark energy share.
- **Call:** `Cosmology.flat(h0: float, om0: float, dark_energy: Lambda | ConstantW | W0Wa = ..., t_cmb0: float = 0.0, n_eff: float = 0.0) -> Cosmology`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `h0` | `float` | km/s/Mpc | The Hubble constant, the expansion rate today. | Finite and above 0. |
| `om0` | `float` | none | The matter share of the density today. | Finite and at least 0. With the radiation share it must be at most 1. |
| `dark_energy` | `Lambda`, `ConstantW` or `W0Wa` | none | The kind of dark energy. | `w`, `w0` and `wa` are finite. |
| `t_cmb0` | `float` | K | The temperature of the cosmic microwave background today. | Finite and at least 0. Use 2.725. |
| `n_eff` | `float` | none | The number of neutrino kinds. | Finite and at least 0. Use 3.046. |

- **Result:** A `Cosmology` object. It holds the checked model. Its field `parameters` is a tuple of numbers; read the values with `model_values`.
- **Errors:**
  - `InvalidInputError` (a `CosmoError` and an `Exception`): an input is outside its limits, or `om0` plus the radiation share is above 1. `error.name` names the input to correct.
  - `NoValueError` (a `CosmoError` and an `Exception`): the radiation density does not fit in the number type. Use a smaller `t_cmb0`.
  - `TypeError`: `dark_energy` is not `Lambda`, `ConstantW` or `W0Wa`.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
values = pc.model_values(model)
print(f"curvature share: {values.ok0:.6f}")
```

Output:

```text
curvature share: 0.000000
```

- **Method:** It checks each input and sets the dark energy share to one minus the other shares.

### `Cosmology.curved`

- **In plain words:** Makes a model of an open, closed or flat universe. Use it when you want to give the dark energy share yourself.
- **Call:** `Cosmology.curved(h0: float, om0: float, ode0: float, dark_energy: Lambda | ConstantW | W0Wa = ..., t_cmb0: float = 0.0, n_eff: float = 0.0) -> Cosmology`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `h0` | `float` | km/s/Mpc | The Hubble constant, the expansion rate today. | Finite and above 0. |
| `om0` | `float` | none | The matter share of the density today. | Finite and at least 0. With the radiation share it must be at most 1. |
| `ode0` | `float` | none | The dark energy share today. | Finite and at least 0. |
| `dark_energy` | `Lambda`, `ConstantW` or `W0Wa` | none | The kind of dark energy. | `w`, `w0` and `wa` are finite. |
| `t_cmb0` | `float` | K | The temperature of the cosmic microwave background today. | Finite and at least 0. Use 2.725. |
| `n_eff` | `float` | none | The number of neutrino kinds. | Finite and at least 0. Use 3.046. |

- **Result:** A `Cosmology` object. It holds the checked model. Its field `parameters` is a tuple of numbers; read the values with `model_values`.
- **Errors:**
  - `InvalidInputError` (a `CosmoError` and an `Exception`): an input is outside its limits, or `om0` plus the radiation share is above 1. `error.name` names the input to correct.
  - `NoValueError` (a `CosmoError` and an `Exception`): the radiation density does not fit in the number type. Use a smaller `t_cmb0`.
  - `TypeError`: `dark_energy` is not `Lambda`, `ConstantW` or `W0Wa`.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.curved(67.5, 0.3, 0.6, t_cmb0=2.725, n_eff=3.046)
values = pc.model_values(model)
print(f"curvature share: {values.ok0:.6f}")
```

Output:

```text
curvature share: 0.099908
```

- **Method:** It checks each input and derives the curvature share.

### `model_values`

- **In plain words:** Tells you the checked numbers of a model, such as the dark energy share that the library worked out. Use it to see what `Cosmology.flat` made.
- **Call:** `model_values(model: Cosmology) -> ModelValues`; the single precision form is `model_values_f32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model. | A model that was checked when you made it. |

- **Result:** A `ModelValues` object with these fields: `h0` (km/s/Mpc, the expansion rate today), `om0` (matter share), `ode0` (dark energy share), `ogamma0` (photon share), `onu0` (neutrino share), `or0` (radiation share, the sum of the photon and neutrino shares), `ok0` (curvature share) and `flat` (`True` for a flat model). All shares have no unit and are values today.
- **Errors:** None. The model is checked when you make it.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
values = pc.model_values(model)
print(f"ode0: {values.ode0:.6f}")
print(f"or0: {values.or0:.8f}")
```

Output:

```text
ode0: 0.689908
or0: 0.00009176
```

- **Method:** It reads the checked values of the model. The dark energy share of a flat model is one minus the other shares.

### `e_function`

- **In plain words:** Tells you how fast the universe expands at a redshift, compared with now. Use it when you need the expansion rate as a plain ratio.
- **Call:** `e_function(model: Cosmology, z: float) -> float`; the single precision form is `e_function_f32(model: Cosmology, z: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The redshift. | Finite and at least 0. |

- **Result:** `float`. A number with no unit. It is 1 at redshift 0 and grows with `z`.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `z` is not finite or is below 0. Give `z` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use another input or another model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.e_function(model, 1.0)
print(f"e_function at z 1: {result:.6f}")
```

Output:

```text
e_function at z 1: 1.780836
```

- **Method:** It adds the matter, radiation, curvature and dark energy terms and takes the square root.

### `inv_e_function`

- **In plain words:** Tells you the inverse of the expansion ratio at a redshift. Use it when you build your own distance or time integral.
- **Call:** `inv_e_function(model: Cosmology, z: float) -> float`; the single precision form is `inv_e_function_f32(model: Cosmology, z: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The redshift. | Finite and at least 0. |

- **Result:** `float`. A number with no unit. It is 1 at redshift 0 and falls with `z`.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `z` is not finite or is below 0. Give `z` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use another input or another model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.inv_e_function(model, 1.0)
print(f"inv_e_function at z 1: {result:.6f}")
```

Output:

```text
inv_e_function at z 1: 0.561534
```

- **Method:** It computes one divided by `e_function`.

### `hubble_parameter`

- **In plain words:** Tells you how fast space expands at a redshift, in km/s for each Mpc of distance. Use it when you need the real expansion rate, not a ratio.
- **Call:** `hubble_parameter(model: Cosmology, z: float) -> float`; the single precision form is `hubble_parameter_f32(model: Cosmology, z: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The redshift. | Finite and at least 0. |

- **Result:** `float`. The Hubble parameter in km/s/Mpc.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `z` is not finite or is below 0. Give `z` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use another input or another model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.hubble_parameter(model, 1.0)
print(f"hubble_parameter at z 1: {result:.6f}")
```

Output:

```text
hubble_parameter at z 1: 120.206420
```

- **Method:** It multiplies the Hubble constant of the model by `e_function`.

### `omega_matter`

- **In plain words:** Tells you what share of the total density is matter at a redshift. Use it to see when matter ruled the universe.
- **Call:** `omega_matter(model: Cosmology, z: float) -> float`; the single precision form is `omega_matter_f32(model: Cosmology, z: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The redshift. | Finite and at least 0. |

- **Result:** `float`. A fraction with no unit.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `z` is not finite or is below 0. Give `z` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): The total density is not above 0 at this `z`. Use another input or another model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.omega_matter(model, 1.0)
print(f"omega_matter at z 1: {result:.6f}")
```

Output:

```text
omega_matter at z 1: 0.781995
```

- **Method:** It scales the matter density of today to this redshift and divides by the total.

### `omega_dark_energy`

- **In plain words:** Tells you what share of the total density is dark energy at a redshift. Use it to see when dark energy began to matter.
- **Call:** `omega_dark_energy(model: Cosmology, z: float) -> float`; the single precision form is `omega_dark_energy_f32(model: Cosmology, z: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The redshift. | Finite and at least 0. |

- **Result:** `float`. A fraction with no unit.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `z` is not finite or is below 0. Give `z` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): The total density is not above 0 at this `z`. Use another input or another model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.omega_dark_energy(model, 1.0)
print(f"omega_dark_energy at z 1: {result:.6f}")
```

Output:

```text
omega_dark_energy at z 1: 0.217542
```

- **Method:** It scales the dark energy density to this redshift and divides by the total.

### `omega_photon`

- **In plain words:** Tells you what share of the total density is light from the cosmic microwave background at a redshift. Use it for the early universe.
- **Call:** `omega_photon(model: Cosmology, z: float) -> float`; the single precision form is `omega_photon_f32(model: Cosmology, z: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The redshift. | Finite and at least 0. |

- **Result:** `float`. A fraction with no unit. It is 0 for a model with no radiation.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `z` is not finite or is below 0. Give `z` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): The total density is not above 0 at this `z`. Use another input or another model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.omega_photon(model, 1.0)
print(f"omega_photon at z 1: {result:.6f}")
```

Output:

```text
omega_photon at z 1: 0.000274
```

- **Method:** It scales the photon density to this redshift and divides by the total.

### `omega_neutrino`

- **In plain words:** Tells you what share of the total density is neutrinos at a redshift. Neutrinos are very light particles. Use it for the early universe.
- **Call:** `omega_neutrino(model: Cosmology, z: float) -> float`; the single precision form is `omega_neutrino_f32(model: Cosmology, z: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The redshift. | Finite and at least 0. |

- **Result:** `float`. A fraction with no unit. It is 0 for a model with no radiation.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `z` is not finite or is below 0. Give `z` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): The total density is not above 0 at this `z`. Use another input or another model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.omega_neutrino(model, 1.0)
print(f"omega_neutrino at z 1: {result:.6f}")
```

Output:

```text
omega_neutrino at z 1: 0.000189
```

- **Method:** It scales the neutrino density to this redshift and divides by the total.

### `omega_curvature`

- **In plain words:** Tells you what share of the total density comes from the bend of space at a redshift. It is 0 for a flat universe.
- **Call:** `omega_curvature(model: Cosmology, z: float) -> float`; the single precision form is `omega_curvature_f32(model: Cosmology, z: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The redshift. | Finite and at least 0. |

- **Result:** `float`. A fraction with no unit. It is above 0 for an open model and below 0 for a closed model.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `z` is not finite or is below 0. Give `z` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): The total density is not above 0 at this `z`. Use another input or another model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.omega_curvature(model, 1.0)
print(f"omega_curvature at z 1: {result:.6f}")
```

Output:

```text
omega_curvature at z 1: 0.000000
```

- **Method:** It scales the curvature term to this redshift and divides by the total.

### `critical_density`

- **In plain words:** Tells you how much mass in each cubic metre makes the universe exactly flat, at a redshift. Use it to turn density fractions into real densities.
- **Call:** `critical_density(model: Cosmology, z: float) -> float`; the single precision form is `critical_density_f32(model: Cosmology, z: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The redshift. | Finite and at least 0. |

- **Result:** `float`. The critical density in kg/m^3.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `z` is not finite or is below 0. Give `z` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use another input or another model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.critical_density(model, 1.0)
print(f"critical_density at z 1: {result:.6f}")
```

Output:

```text
critical_density at z 1: 0.000000
```

- **Method:** It computes three times the square of the Hubble parameter, divided by eight pi times the gravity constant.

### `dark_energy_density_scale`

- **In plain words:** Tells you how much the dark energy density changed since today, at a redshift. Use it to compare dark energy models.
- **Call:** `dark_energy_density_scale(model: Cosmology, z: float) -> float`; the single precision form is `dark_energy_density_scale_f32(model: Cosmology, z: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The redshift. | Finite and at least 0. |

- **Result:** `float`. A number with no unit. It is 1 at redshift 0, and always 1 for a cosmological constant.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `z` is not finite or is below 0. Give `z` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): The result does not fit in the number type. Use another input or another model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.dark_energy_density_scale(model, 1.0)
print(f"dark_energy_density_scale at z 1: {result:.6f}")
```

Output:

```text
dark_energy_density_scale at z 1: 1.000000
```

- **Method:** It uses the closed formula of the dark energy model of `c`.

### `dark_energy_w`

- **In plain words:** Tells you the pressure ratio of dark energy at a redshift. This ratio is called `w`. Use it to see how a dark energy model changes with time.
- **Call:** `dark_energy_w(model: Cosmology, z: float) -> float`; the single precision form is `dark_energy_w_f32(model: Cosmology, z: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The redshift. | Finite and at least 0. |

- **Result:** `float`. The value of `w`, with no unit. It is -1 for a cosmological constant.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `z` is not finite or is below 0. Give `z` in its limits; `error.name` names the input.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.dark_energy_w(model, 1.0)
print(f"dark_energy_w at z 1: {result:.6f}")
```

Output:

```text
dark_energy_w at z 1: -1.000000
```

- **Method:** It evaluates the `w` rule of the dark energy model of `c`.

### `hubble_distance`

- **In plain words:** Tells you the basic length scale of the model: the speed of light divided by the Hubble constant. Use it as a quick scale for distances.
- **Call:** `hubble_distance(model: Cosmology) -> float`; the single precision form is `hubble_distance_f32(model: Cosmology) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |

- **Result:** `float`. The Hubble distance in Mpc.
- **Errors:**
- None. A model error occurs when you make the model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.hubble_distance(model)
print(f"hubble_distance: {result:.6f}")
```

Output:

```text
hubble_distance: 4441.369748
```

- **Method:** It divides the speed of light by the Hubble constant.

### `comoving_distance`

- **In plain words:** Tells you how far away an object is today, along the line of sight, when you know its redshift. Use it for maps of galaxies.
- **Call:** `comoving_distance(model: Cosmology, z: float) -> float`; the single precision form is `comoving_distance_f32(model: Cosmology, z: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The redshift. | Finite and at least 0. |

- **Result:** `float`. The comoving distance in Mpc.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `z` is not finite or is below 0. Give `z` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use another input or another model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.comoving_distance(model, 1.0)
print(f"comoving_distance at z 1: {result:.6f}")
```

Output:

```text
comoving_distance at z 1: 3405.769255
```

- **Method:** It integrates the inverse expansion ratio from redshift 0 to `z` with a fixed Gauss rule.

### `transverse_comoving_distance`

- **In plain words:** Tells you the distance to use to convert an angle on the sky into a length across the line of sight, today. It differs from the line-of-sight distance only in a curved universe.
- **Call:** `transverse_comoving_distance(model: Cosmology, z: float) -> float`; the single precision form is `transverse_comoving_distance_f32(model: Cosmology, z: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The redshift. | Finite and at least 0. |

- **Result:** `float`. The transverse comoving distance in Mpc.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `z` is not finite or is below 0. Give `z` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use another input or another model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.transverse_comoving_distance(model, 1.0)
print(f"transverse_comoving_distance at z 1: {result:.6f}")
```

Output:

```text
transverse_comoving_distance at z 1: 3405.769255
```

- **Method:** It takes the comoving distance and bends it by the curvature of the model.

### `luminosity_distance`

- **In plain words:** Tells you the distance that links how bright an object looks to how bright it really is. Use it for supernovae and other standard candles.
- **Call:** `luminosity_distance(model: Cosmology, z: float) -> float`; the single precision form is `luminosity_distance_f32(model: Cosmology, z: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The redshift. | Finite and at least 0. |

- **Result:** `float`. The luminosity distance in Mpc.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `z` is not finite or is below 0. Give `z` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use another input or another model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.luminosity_distance(model, 1.0)
print(f"luminosity_distance at z 1: {result:.6f}")
```

Output:

```text
luminosity_distance at z 1: 6811.538511
```

- **Method:** It multiplies the transverse comoving distance by one plus `z`.

### `angular_diameter_distance`

- **In plain words:** Tells you the distance that links the size of an object to the angle it covers in the sky. Use it to find the real size of a galaxy or a cluster.
- **Call:** `angular_diameter_distance(model: Cosmology, z: float) -> float`; the single precision form is `angular_diameter_distance_f32(model: Cosmology, z: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The redshift. | Finite and at least 0. |

- **Result:** `float`. The angular diameter distance in Mpc.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `z` is not finite or is below 0. Give `z` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use another input or another model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.angular_diameter_distance(model, 1.0)
print(f"angular_diameter_distance at z 1: {result:.6f}")
```

Output:

```text
angular_diameter_distance at z 1: 1702.884628
```

- **Method:** It divides the transverse comoving distance by one plus `z`.

### `comoving_distance_between`

- **In plain words:** Tells you how far apart two objects are along the line of sight, when you know both redshifts.
- **Call:** `comoving_distance_between(model: Cosmology, z1: float, z2: float) -> float`; the single precision form is `comoving_distance_between_f32(model: Cosmology, z1: float, z2: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z1` | `float` | none | The first redshift. | Finite and at least 0. |
| `z2` | `float` | none | The second redshift. | Finite, at least 0 and at least `z1`. |

- **Result:** `float`. The comoving distance between the two redshifts in Mpc.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`. Give `z` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use another input or another model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.comoving_distance_between(model, 0.5, 1.0)
print(f"comoving_distance_between: {result:.6f}")
```

Output:

```text
comoving_distance_between: 1454.033297
```

- **Method:** It integrates the inverse expansion ratio from `z1` to `z2`.

### `angular_diameter_distance_between`

- **In plain words:** Tells you the distance that links size and angle for an object at `z2` seen from an observer at `z1`. Use it for gravitational lenses.
- **Call:** `angular_diameter_distance_between(model: Cosmology, z1: float, z2: float) -> float`; the single precision form is `angular_diameter_distance_between_f32(model: Cosmology, z1: float, z2: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z1` | `float` | none | The first redshift. | Finite and at least 0. |
| `z2` | `float` | none | The second redshift. | Finite, at least 0 and at least `z1`. |

- **Result:** `float`. The angular diameter distance in Mpc.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`. Give `z` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use another input or another model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.angular_diameter_distance_between(model, 0.5, 1.0)
print(f"angular_diameter_distance_between: {result:.6f}")
```

Output:

```text
angular_diameter_distance_between: 727.016649
```

- **Method:** It bends the comoving distance between the two redshifts by the curvature and divides by one plus `z2`.

### `distance_modulus`

- **In plain words:** Tells you the difference between how bright an object looks and how bright it really is, in magnitudes. Use it to compare supernova data with a model.
- **Call:** `distance_modulus(model: Cosmology, z: float) -> float`; the single precision form is `distance_modulus_f32(model: Cosmology, z: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The redshift. | Finite and at least 0. |

- **Result:** `float`. The distance modulus in magnitudes.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `z` is not finite or is below 0. Give `z` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): The luminosity distance is 0, which happens at `z` = 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use another input or another model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.distance_modulus(model, 1.0)
print(f"distance_modulus at z 1: {result:.6f}")
```

Output:

```text
distance_modulus at z 1: 44.166226
```

- **Method:** It takes five times the base-10 logarithm of the luminosity distance in Mpc and adds 25.

### `proper_kpc_per_arcmin`

- **In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object was when its light left. Use it to turn an angle on an image into a real size.
- **Call:** `proper_kpc_per_arcmin(model: Cosmology, z: float) -> float`; the single precision form is `proper_kpc_per_arcmin_f32(model: Cosmology, z: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The redshift. | Finite and at least 0. |

- **Result:** `float`. A length in kpc for each arcminute, at the time of emission.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `z` is not finite or is below 0. Give `z` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use another input or another model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.proper_kpc_per_arcmin(model, 1.0)
print(f"proper_kpc_per_arcmin at z 1: {result:.6f}")
```

Output:

```text
proper_kpc_per_arcmin at z 1: 495.349059
```

- **Method:** It multiplies the angular diameter distance by the angle of one arcminute.

### `comoving_kpc_per_arcmin`

- **In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, measured as today. Use it for maps in comoving units.
- **Call:** `comoving_kpc_per_arcmin(model: Cosmology, z: float) -> float`; the single precision form is `comoving_kpc_per_arcmin_f32(model: Cosmology, z: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The redshift. | Finite and at least 0. |

- **Result:** `float`. A length in comoving kpc for each arcminute.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `z` is not finite or is below 0. Give `z` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use another input or another model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.comoving_kpc_per_arcmin(model, 1.0)
print(f"comoving_kpc_per_arcmin at z 1: {result:.6f}")
```

Output:

```text
comoving_kpc_per_arcmin at z 1: 990.698118
```

- **Method:** It multiplies the transverse comoving distance by the angle of one arcminute.

### `comoving_volume`

- **In plain words:** Tells you how much space lies inside a shell around us, up to a redshift, over the whole sky. Use it to count how many galaxies a survey can hold.
- **Call:** `comoving_volume(model: Cosmology, z: float) -> float`; the single precision form is `comoving_volume_f32(model: Cosmology, z: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The redshift. | Finite and at least 0. |

- **Result:** `float`. The comoving volume in Mpc^3.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `z` is not finite or is below 0. Give `z` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use another input or another model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.comoving_volume(model, 1.0)
print(f"comoving_volume at z 1: {result:.6f}")
```

Output:

```text
comoving_volume at z 1: 165475716919.473938
```

- **Method:** It uses the volume of a sphere in flat space and the curved-space form for an open or closed model.

### `differential_comoving_volume`

- **In plain words:** Tells you how much space lies in a thin slice of redshift, in one patch of sky. Use it to predict how many objects a survey sees at each redshift.
- **Call:** `differential_comoving_volume(model: Cosmology, z: float) -> float`; the single precision form is `differential_comoving_volume_f32(model: Cosmology, z: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The redshift. | Finite and at least 0. |

- **Result:** `float`. The volume in Mpc^3 for each unit of redshift and each steradian (a steradian is a unit of sky area).
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `z` is not finite or is below 0. Give `z` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use another input or another model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.differential_comoving_volume(model, 1.0)
print(f"differential_comoving_volume at z 1: {result:.6f}")
```

Output:

```text
differential_comoving_volume at z 1: 28928337825.637608
```

- **Method:** It multiplies the square of the transverse distance by the Hubble distance and the inverse expansion ratio.

### `hubble_time`

- **In plain words:** Tells you the basic time scale of the model: one divided by the Hubble constant. It is about the age of the universe.
- **Call:** `hubble_time(model: Cosmology) -> float`; the single precision form is `hubble_time_f32(model: Cosmology) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |

- **Result:** `float`. The Hubble time in Gyr (one Gyr is one billion years).
- **Errors:**
- None. A model error occurs when you make the model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.hubble_time(model)
print(f"hubble_time: {result:.6f}")
```

Output:

```text
hubble_time: 14.485811
```

- **Method:** It divides a fixed constant by the Hubble constant.

### `lookback_time`

- **In plain words:** Tells you how long ago the light of an object left it, when you know its redshift. Use it to say how old the light is.
- **Call:** `lookback_time(model: Cosmology, z: float) -> float`; the single precision form is `lookback_time_f32(model: Cosmology, z: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The redshift. | Finite and at least 0. |

- **Result:** `float`. The lookback time in Gyr.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `z` is not finite or is below 0. Give `z` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use another input or another model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.lookback_time(model, 1.0)
print(f"lookback_time at z 1: {result:.6f}")
```

Output:

```text
lookback_time at z 1: 7.958689
```

- **Method:** It integrates the time step of the expansion from redshift 0 to `z`.

### `age`

- **In plain words:** Tells you how old the universe was when the light of an object left it. Use it to date events in the history of the universe.
- **Call:** `age(model: Cosmology, z: float) -> float`; the single precision form is `age_f32(model: Cosmology, z: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The redshift. | Finite and at least 0. |

- **Result:** `float`. The age in Gyr.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `z` is not finite or is below 0. Give `z` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Use another input or another model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.age(model, 1.0)
print(f"age at z 1: {result:.6f}")
```

Output:

```text
age at z 1: 5.873639
```

- **Method:** It integrates the time step of the expansion from redshift `z` to the earliest time.

### `redshift_at_comoving_distance`

- **In plain words:** Tells you the redshift of an object, when you know its comoving distance. Use it to turn a map position into a redshift.
- **Call:** `redshift_at_comoving_distance(model: Cosmology, value: float) -> float`; the single precision form is `redshift_at_comoving_distance_f32(model: Cosmology, value: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `value` | `float` | Mpc | The comoving distance in Mpc. | Finite and at least 0. |

- **Result:** `float`. The redshift, no unit.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `value` is not finite or is below 0. Give `value` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): The target is below the value at redshift 0, or above the value at the search limit. Use another input or another model.
- `NoConvergenceError` (a `CosmoError` and an `Exception`): the search does not finish in 200 steps. Check that `value` is a plausible number for this model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.redshift_at_comoving_distance(model, 3000.0)
print(f"redshift for 3000.0 Mpc: {result:.6f}")
```

Output:

```text
redshift for 3000.0 Mpc: 0.844666
```

- **Method:** It searches for the redshift with a bracket and bisection on `comoving_distance`.

### `redshift_at_luminosity_distance`

- **In plain words:** Tells you the redshift of an object, when you know its luminosity distance. Use it when you measure how bright a standard candle is.
- **Call:** `redshift_at_luminosity_distance(model: Cosmology, value: float) -> float`; the single precision form is `redshift_at_luminosity_distance_f32(model: Cosmology, value: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `value` | `float` | Mpc | The luminosity distance in Mpc. | Finite and at least 0. |

- **Result:** `float`. The redshift, no unit.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `value` is not finite or is below 0. Give `value` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): The target is below the value at redshift 0, or above the value at the search limit. Use another input or another model.
- `NoConvergenceError` (a `CosmoError` and an `Exception`): the search does not finish in 200 steps. Check that `value` is a plausible number for this model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.redshift_at_luminosity_distance(model, 6811.5)
print(f"redshift for 6811.5 Mpc: {result:.6f}")
```

Output:

```text
redshift for 6811.5 Mpc: 0.999995
```

- **Method:** It searches for the redshift with a bracket and bisection on `luminosity_distance`.

### `redshift_at_distance_modulus`

- **In plain words:** Tells you the redshift of an object, when you know its distance modulus. Use it for supernova magnitudes.
- **Call:** `redshift_at_distance_modulus(model: Cosmology, value: float) -> float`; the single precision form is `redshift_at_distance_modulus_f32(model: Cosmology, value: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `value` | `float` | mag | The distance modulus in magnitudes. | Finite. |

- **Result:** `float`. The redshift, no unit.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `value` is not finite, or the distance it gives is not a finite number. Give `value` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): The target is below the value at redshift 0, or above the value at the search limit. Use another input or another model.
- `NoConvergenceError` (a `CosmoError` and an `Exception`): the search does not finish in 200 steps. Check that `value` is a plausible number for this model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.redshift_at_distance_modulus(model, 44.0)
print(f"redshift for 44.0 mag: {result:.6f}")
```

Output:

```text
redshift for 44.0 mag: 0.939742
```

- **Method:** It turns the modulus into a luminosity distance and searches for the redshift.

### `redshift_at_lookback_time`

- **In plain words:** Tells you the redshift of an object, when you know how long ago its light left. Use it to turn a time into a redshift.
- **Call:** `redshift_at_lookback_time(model: Cosmology, value: float) -> float`; the single precision form is `redshift_at_lookback_time_f32(model: Cosmology, value: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `value` | `float` | Gyr | The lookback time in Gyr. | Finite and at least 0. |

- **Result:** `float`. The redshift, no unit.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `value` is not finite or is below 0. Give `value` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): The target is below the value at redshift 0, or above the value at the search limit. Use another input or another model.
- `NoConvergenceError` (a `CosmoError` and an `Exception`): the search does not finish in 200 steps. Check that `value` is a plausible number for this model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.redshift_at_lookback_time(model, 8.0)
print(f"redshift for 8.0 Gyr: {result:.6f}")
```

Output:

```text
redshift for 8.0 Gyr: 1.010214
```

- **Method:** It searches for the redshift with a bracket and bisection on `lookback_time`.

### `redshift_at_age`

- **In plain words:** Tells you the redshift at which the universe had a given age. Use it to ask what redshift matches a time after the start.
- **Call:** `redshift_at_age(model: Cosmology, value: float) -> float`; the single precision form is `redshift_at_age_f32(model: Cosmology, value: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `value` | `float` | Gyr | The age in Gyr. | Finite and above 0. |

- **Result:** `float`. The redshift, no unit.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `value` is not finite or is not above 0. Give `value` in its limits; `error.name` names the input.
- `NoValueError` (a `CosmoError` and an `Exception`): The target is below the value at redshift 0, or above the value at the search limit. Use another input or another model.
- `NoConvergenceError` (a `CosmoError` and an `Exception`): the search does not finish in 200 steps. Check that `value` is a plausible number for this model.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.redshift_at_age(model, 5.0)
print(f"redshift for 5.0 Gyr: {result:.6f}")
```

Output:

```text
redshift for 5.0 Gyr: 1.243731
```

- **Method:** It searches for the redshift with a bracket and bisection on `age`.

### `proper_kpc_per_arcsec`

- **In plain words:** The length across the line of sight, in proper kpc, that one arcsecond covers at redshift `z`: `proper_kpc_per_arcmin` divided by 60.
- **Call:** `proper_kpc_per_arcsec(model: Cosmology, z: float) -> float`; the single precision form is `proper_kpc_per_arcsec_f32(model: Cosmology, z: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The the redshift. | Finite, at least 0. |

- **Result:** `float` A length in kpc for each arcsecond, at the time of emission.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `z` is not finite or is below 0. Give `z` in its limits. `error.name` names the input.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.proper_kpc_per_arcsec(model, 1.0)
print(f"proper_kpc_per_arcsec: {result:.6f}")
```

Output:

```text
proper_kpc_per_arcsec: 8.255818
```

- **Method:** It divides `proper_kpc_per_arcmin` by 60.

### `lookback_time_between`

- **In plain words:** The time in Gyr from redshift `z2` to redshift `z1`, as one integral of dz / ((1+z) H(z)).
- **Call:** `lookback_time_between(model: Cosmology, z1: float, z2: float) -> float`; the single precision form is `lookback_time_between_f32(model: Cosmology, z1: float, z2: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z1` | `float` | none | The the lower redshift. | Finite, at least 0. |
| `z2` | `float` | none | The the higher redshift. | Finite, at least `z1`. |

- **Result:** `float` A time in Gyr.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): an input is not finite, is below 0, or `z2` is below `z1`. Give redshifts in their limits. `error.name` names the input.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.lookback_time_between(model, 0.5, 1.0)
print(f"lookback_time_between: {result:.6f}")
```

Output:

```text
lookback_time_between: 2.748376
```

- **Method:** It adds up dz / ((1+z) H(z)) from `z1` to `z2` in one integral.

### `survey_comoving_volume`

- **In plain words:** The comoving volume in Mpc^3 of a survey between `z1` and `z2` that covers `area_deg2` square degrees: `comoving_volume_between` times area over the whole sky (4 pi (180/pi)^2 square degrees).
- **Call:** `survey_comoving_volume(model: Cosmology, z1: float, z2: float, area_deg2: float) -> float`; the single precision form is `survey_comoving_volume_f32(model: Cosmology, z1: float, z2: float, area_deg2: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z1` | `float` | none | The the lower redshift. | Finite, at least 0. |
| `z2` | `float` | none | The the higher redshift. | Finite, at least `z1`. |
| `area_deg2` | `float` | square degrees | The the sky area of the survey. | Above 0, at most the whole sky. |

- **Result:** `float` A comoving volume in Mpc^3.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): an input is outside its limits. Give inputs in their limits. `error.name` names the input.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.survey_comoving_volume(model, 0.5, 1.0, 100.0)
print(f"survey_comoving_volume: {result:.6e}")
```

Output:

```text
survey_comoving_volume: 3.256332e+08
```

- **Method:** It multiplies the volume of the shell between the redshifts by the survey area over the whole sky.

### `luminosity_erg_s`

- **In plain words:** The luminosity in erg/s from a flux in erg/s/cm^2: 4 pi D_L^2 F. For nu F_nu or lambda F_lambda it gives nu L_nu or lambda L_lambda at the rest frequency or wavelength. `f64` only.
- **Call:** `luminosity_erg_s(model: Cosmology, z: float, flux_erg_s_cm2: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The the redshift. | Finite, above 0. |
| `flux_erg_s_cm2` | `float` | erg/s/cm^2 | The the observed flux. | Finite, at least 0. |

- **Result:** `float` A luminosity in erg/s.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): the flux is below 0 or not finite, or `z` is invalid. Give inputs in their limits. `error.name` names the input.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.luminosity_erg_s(model, 0.1, 1e-12)
print(f"luminosity_erg_s: {result:.6e}")
```

Output:

```text
luminosity_erg_s: 2.722233e+43
```

- **Method:** It multiplies the flux by 4 pi times the square of the luminosity distance.

### `flux_erg_s_cm2`

- **In plain words:** The inverse of `luminosity_erg_s`. `f64` only.
- **Call:** `flux_erg_s_cm2(model: Cosmology, z: float, luminosity_erg_s: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The the redshift. | Finite, above 0. |
| `luminosity_erg_s` | `float` | erg/s | The the luminosity. | Finite, at least 0. |

- **Result:** `float` A flux in erg/s/cm^2.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): the luminosity is below 0 or not finite, or `z` is 0 or invalid. Give inputs in their limits. `error.name` names the input.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.flux_erg_s_cm2(model, 0.1, 1e40)
print(f"flux_erg_s_cm2: {result:.6e}")
```

Output:

```text
flux_erg_s_cm2: 3.673455e-16
```

- **Method:** It divides the luminosity by 4 pi times the square of the luminosity distance.

### `band_luminosity_erg_s`

- **In plain words:** The luminosity in a rest-frame energy band from the flux in the same observed band, for a photon spectrum proportional to E^(-Gamma): 4 pi D_L^2 F (1+z)^(Gamma - 2). `photon_index` has no default. `f64` only.
- **Call:** `band_luminosity_erg_s(model: Cosmology, z: float, flux_erg_s_cm2: float, photon_index: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The the redshift. | Finite, above 0. |
| `flux_erg_s_cm2` | `float` | erg/s/cm^2 | The the observed flux in the band. | Finite, at least 0. |
| `photon_index` | `float` | none | The the slope of the photon spectrum. | Finite; no default. |

- **Result:** `float` A luminosity in erg/s in the same band at the source.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): an input is invalid or not finite. Give inputs in their limits. `error.name` names the input.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.band_luminosity_erg_s(model, 0.5, 1e-13, 1.8)
print(f"band_luminosity_erg_s: {result:.6e}")
```

Output:

```text
band_luminosity_erg_s: 9.456215e+43
```

- **Method:** It multiplies the flux by 4 pi times the square of the luminosity distance and by (1+z) to the power photon_index minus 2.

### `virial_overdensity_bn98`

- **In plain words:** Tells you how many times the critical density the mean density inside a just-collapsed halo is, at a redshift. Use it to pick the halo edge.
- **Call:** `virial_overdensity_bn98(model: Cosmology, z: float) -> float`; the single precision form is `virial_overdensity_bn98_f32(model: Cosmology, z: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The the redshift. | Finite, at least 0. |

- **Result:** `float` The mean density inside a just-collapsed halo, in multiples of the critical density.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): `z` is invalid, or the model is not flat with a cosmological constant. Use such a model. `error.name` names the input.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.virial_overdensity_bn98(model, 0.0)
print(f"virial_overdensity_bn98: {result:.6f}")
```

Output:

```text
virial_overdensity_bn98: 102.504979
```

- **Method:** It uses the fit of Bryan and Norman (1998).

### `halo_radius_kpc`

- **In plain words:** Tells you the radius of a halo of a given mass, in kpc. Use it to size a halo from its mass.
- **Call:** `halo_radius_kpc(model: Cosmology, z: float, mass_msun: float, overdensity: float) -> float`; the single precision form is `halo_radius_kpc_f32(model: Cosmology, z: float, mass_msun: float, overdensity: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The the redshift. | Finite, at least 0. |
| `mass_msun` | `float` | solar masses | The the halo mass. | Finite, above 0. |
| `overdensity` | `float` | none | The the mean density inside the radius, in critical densities at `z`. | Finite, above 0. |

- **Result:** `float` The proper radius in kpc.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): an input is invalid, or the result is not finite. Give inputs in their limits. `error.name` names the input.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.halo_radius_kpc(model, 0.0, 1000000000000.0, 200.0)
print(f"halo_radius_kpc: {result:.6f}")
```

Output:

```text
halo_radius_kpc: 211.341368
```

- **Method:** The mean density inside the radius is overdensity times the critical density, which gives the radius.

### `halo_mass_msun`

- **In plain words:** Tells you the mass of a halo of a given radius, in solar masses. Use it to weigh a halo from its size.
- **Call:** `halo_mass_msun(model: Cosmology, z: float, radius_kpc: float, overdensity: float) -> float`; the single precision form is `halo_mass_msun_f32(model: Cosmology, z: float, radius_kpc: float, overdensity: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `model` | `Cosmology` | none | The universe model, made with `Cosmology.flat` or `Cosmology.curved`. | A model that was checked when you made it. |
| `z` | `float` | none | The the redshift. | Finite, at least 0. |
| `radius_kpc` | `float` | kpc | The the proper halo radius. | Finite, above 0. |
| `overdensity` | `float` | none | The the mean density inside the radius, in critical densities at `z`. | Finite, above 0. |

- **Result:** `float` The mass in solar masses.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): an input is invalid, or the result is not finite. Give inputs in their limits. `error.name` names the input.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
result = pc.halo_mass_msun(model, 0.0, 200.0, 200.0)
print(f"halo_mass_msun: {result:.6e}")
```

Output:

```text
halo_mass_msun: 8.474936e+11
```

- **Method:** It is the inverse of `halo_radius_kpc`.

### `nfw_density_msun_kpc3`

- **In plain words:** Tells you how dense a dark matter halo is at a distance from its centre. Use it for the radial density of an NFW halo.
- **Call:** `nfw_density_msun_kpc3(mass_msun: float, radius_kpc: float, concentration: float, r_kpc: float) -> float`; the single precision form is `nfw_density_msun_kpc3_f32(mass_msun: float, radius_kpc: float, concentration: float, r_kpc: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mass_msun` | `float` | solar masses | The the mass inside `radius_kpc`. | Finite, above 0. |
| `radius_kpc` | `float` | kpc | The the halo radius. | Finite, above 0. |
| `concentration` | `float` | none | The the halo radius divided by its scale radius. | Finite, above 0. |
| `r_kpc` | `float` | kpc | The the distance from the centre. | Finite, above 0. |

- **Result:** `float` The density in solar masses per kpc^3.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): an input is invalid, or `r_kpc` is 0. Give inputs in their limits. `error.name` names the input.
- **Example:**

```python
import pyrmathcosmo as pc

result = pc.nfw_density_msun_kpc3(1000000000000.0, 200.0, 10.0, 20.0)
print(f"nfw_density_msun_kpc3: {result:.6e}")
```

Output:

```text
nfw_density_msun_kpc3: 1.670331e+06
```

- **Method:** It uses the profile of Navarro, Frenk and White (1997).

### `nfw_enclosed_mass_msun`

- **In plain words:** Tells you how much mass of an NFW halo lies inside a distance from its centre.
- **Call:** `nfw_enclosed_mass_msun(mass_msun: float, radius_kpc: float, concentration: float, r_kpc: float) -> float`; the single precision form is `nfw_enclosed_mass_msun_f32(mass_msun: float, radius_kpc: float, concentration: float, r_kpc: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mass_msun` | `float` | solar masses | The the mass inside `radius_kpc`. | Finite, above 0. |
| `radius_kpc` | `float` | kpc | The the halo radius. | Finite, above 0. |
| `concentration` | `float` | none | The the halo radius divided by its scale radius. | Finite, above 0. |
| `r_kpc` | `float` | kpc | The the distance from the centre. | Finite, at least 0. |

- **Result:** `float` The mass inside `r_kpc` in solar masses; 0 at the centre.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): an input is invalid. Give inputs in their limits. `error.name` names the input.
- **Example:**

```python
import pyrmathcosmo as pc

result = pc.nfw_enclosed_mass_msun(1000000000000.0, 200.0, 10.0, 20.0)
print(f"nfw_enclosed_mass_msun: {result:.6e}")
```

Output:

```text
nfw_enclosed_mass_msun: 1.297331e+11
```

- **Method:** It uses the profile of Navarro, Frenk and White (1997).

### `nfw_circular_velocity_km_s`

- **In plain words:** Tells you how fast a body orbits in an NFW halo at a distance from its centre, in km/s.
- **Call:** `nfw_circular_velocity_km_s(mass_msun: float, radius_kpc: float, concentration: float, r_kpc: float) -> float`; the single precision form is `nfw_circular_velocity_km_s_f32(mass_msun: float, radius_kpc: float, concentration: float, r_kpc: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mass_msun` | `float` | solar masses | The the mass inside `radius_kpc`. | Finite, above 0. |
| `radius_kpc` | `float` | kpc | The the halo radius. | Finite, above 0. |
| `concentration` | `float` | none | The the halo radius divided by its scale radius. | Finite, above 0. |
| `r_kpc` | `float` | kpc | The the distance from the centre. | Finite, at least 0. |

- **Result:** `float` The circular speed in km/s; 0 at the centre.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): an input is invalid. Give inputs in their limits. `error.name` names the input.
- **Example:**

```python
import pyrmathcosmo as pc

result = pc.nfw_circular_velocity_km_s(1000000000000.0, 200.0, 10.0, 20.0)
print(f"nfw_circular_velocity_km_s: {result:.6f}")
```

Output:

```text
nfw_circular_velocity_km_s: 167.028629
```

- **Method:** It takes the square root of G times the enclosed mass over the distance.

### `nfw_potential_km2_s2`

- **In plain words:** Tells you the gravity potential of an NFW halo at a distance from its centre, in km^2/s^2.
- **Call:** `nfw_potential_km2_s2(mass_msun: float, radius_kpc: float, concentration: float, r_kpc: float) -> float`; the single precision form is `nfw_potential_km2_s2_f32(mass_msun: float, radius_kpc: float, concentration: float, r_kpc: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mass_msun` | `float` | solar masses | The the mass inside `radius_kpc`. | Finite, above 0. |
| `radius_kpc` | `float` | kpc | The the halo radius. | Finite, above 0. |
| `concentration` | `float` | none | The the halo radius divided by its scale radius. | Finite, above 0. |
| `r_kpc` | `float` | kpc | The the distance from the centre. | Finite, at least 0. |

- **Result:** `float` The potential in km^2/s^2; it is negative.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): an input is invalid. Give inputs in their limits. `error.name` names the input.
- **Example:**

```python
import pyrmathcosmo as pc

result = pc.nfw_potential_km2_s2(1000000000000.0, 200.0, 10.0, 20.0)
print(f"nfw_potential_km2_s2: {result:.6e}")
```

Output:

```text
nfw_potential_km2_s2: -1.001196e+05
```

- **Method:** It uses the potential of the profile of Navarro, Frenk and White (1997).

### `nfw_convert_concentration`

- **In plain words:** Tells you the concentration of a halo when you measure its edge at a different overdensity.
- **Call:** `nfw_convert_concentration(concentration: float, overdensity_from: float, overdensity_to: float) -> float`; the single precision form is `nfw_convert_concentration_f32(concentration: float, overdensity_from: float, overdensity_to: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `concentration` | `float` | none | The the concentration at `overdensity_from`. | Finite, above 0. |
| `overdensity_from` | `float` | none | The the overdensity that defines the first edge. | Finite, above 0. |
| `overdensity_to` | `float` | none | The the overdensity that defines the new edge. | Finite, above 0. |

- **Result:** `float` The concentration at the new edge.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): an input is invalid, or no solution is found. Give inputs in their limits. `error.name` names the input.
- **Example:**

```python
import pyrmathcosmo as pc

result = pc.nfw_convert_concentration(5.0, 200.0, 500.0)
print(f"nfw_convert_concentration: {result:.6f}")
```

Output:

```text
nfw_convert_concentration: 3.305156
```

- **Method:** It solves for the new concentration with the same profile.

### `halo_concentration`

- **In plain words:** Tells you the typical concentration of a halo of a given mass and redshift, from a named published relation.
- **Call:** `halo_concentration(key: str, mass_msun_per_h: float, z: float) -> float`; the single precision form is `halo_concentration_f32(key: str, mass_msun_per_h: float, z: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `key` | `str` | none | The the name of the published relation. | One of the relation names. |
| `mass_msun_per_h` | `float` | solar masses per h | The the halo mass. | Finite, above 0. |
| `z` | `float` | none | The the redshift. | Finite, at least 0. |

- **Result:** `float` The median concentration.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): the key is unknown, or an input is invalid. Use a name of the relation list. `error.name` names the input.
- **Example:**

```python
import pyrmathcosmo as pc

result = pc.halo_concentration("duffy2008_200c_full_z0_2", 2000000000000.0, 0.0)
print(f"halo_concentration: {result:.6f}")
```

Output:

```text
halo_concentration: 5.710000
```

- **Method:** It evaluates the named published relation.

### `halo_multiplicity`

- **In plain words:** Tells you the share of mass in halos of a given size, from a named published mass function fit.
- **Call:** `halo_multiplicity(key: str, sigma: float, z: float) -> float`; the single precision form is `halo_multiplicity_f32(key: str, sigma: float, z: float) -> float`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `key` | `str` | none | The the name of the published multiplicity set. | One of the set names. |
| `sigma` | `float` | none | The the rms density fluctuation. | Finite, above 0. |
| `z` | `float` | none | The the redshift. | Finite, at least 0. |

- **Result:** `float` The multiplicity function value.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): the key is unknown, or an input is invalid. Use a name of the set list. `error.name` names the input.
- **Example:**

```python
import pyrmathcosmo as pc

result = pc.halo_multiplicity("tinker2008_table2_delta200", 0.8, 0.0)
print(f"halo_multiplicity: {result:.6e}")
```

Output:

```text
halo_multiplicity: 1.900586e-01
```

- **Method:** It evaluates the named published multiplicity set.

### `cosmology_set_keys`

- **In plain words:** Tells you the names of the published parameter sets. Use a name with `cosmology_set` or `cosmology_from_set`.
- **Call:** `cosmology_set_keys() -> list[str]`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |

- **Result:**  A list of names, newest paper first.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): never, for a valid library. `error.name` names the input.
- **Example:**

```python
import pyrmathcosmo as pc

for key in pc.cosmology_set_keys():
    print(key)
```

Output:

```text
planck2018_ttteee_lowe_lensing
planck2018_ttteee_lowe_lensing_bao
planck2015_ttteee_lowp_lensing_ext
wmap9_ecmb_bao_h0
```

- **Method:** It lists the names in the library.

### `cosmology_set`

- **In plain words:** Tells you the numbers of one published parameter set, each with its two errors. Use it to see what a paper measured.
- **Call:** `cosmology_set(key: str) -> dict`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `key` | `str` | none | The the name of the set. | One of the names of `cosmology_set_keys`. |

- **Result:**  The numbers of the set: for each number, its value and its upper and lower error. A number that the paper does not give is missing.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): the key is unknown. Use a name of `cosmology_set_keys`. `error.name` names the input.
- **Example:**

```python
import pyrmathcosmo as pc

values = pc.cosmology_set("planck2018_ttteee_lowe_lensing")
value, err_plus, err_minus = values["h0"]
print(f"h0: {value} +{err_plus} -{err_minus}")
```

Output:

```text
h0: 67.36 +0.54 -0.54
```

- **Method:** It reads the set from the library.

### `cosmology_from_set`

- **In plain words:** Tells you the flat model of the universe that a published parameter set describes. Use it as the model for any function.
- **Call:** `cosmology_from_set(key: str, *, use_radiation: bool = True) -> Cosmology`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `key` | `str` | none | The the name of the set. | One of the names of `cosmology_set_keys`. |
| `use_radiation` | `bool` | none | The whether to add the radiation of the set. | Optional; true by default. |

- **Result:**  A flat model with a cosmological constant, ready for any function.
- **Errors:**
- `InvalidInputError` (a `CosmoError` and an `Exception`): the key is unknown. Use a name of `cosmology_set_keys`. `error.name` names the input.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.cosmology_from_set("planck2018_ttteee_lowe_lensing")
result = pc.luminosity_distance(model, 1.0)
print(f"luminosity distance at z 1: {result:.6f} Mpc")
```

Output:

```text
luminosity distance at z 1: 6804.729813 Mpc
```

- **Method:** It takes `h0` and `om0` of the set, and its radiation when you ask for it and the set has it.

### Settings

`pc.Settings` holds the numbers and the choices of a calculation: one attribute for each key (a dot is an underscore, so `parameters.h0` is `parameters_h0`, and its standard deviation is `parameters_h0_sd`). Change a value as an attribute, or read a `.yml` file with `Settings.from_file(path)`. `Settings.from_env()` reads the file that `RICEMATH_CONFIG` names, then the variables `RICEMATH_COSMO_*`; the module object `pc.settings` is made the same way at the first use. No folder is searched. The order is defaults, file, environment, program, argument. `load_env_file(path)` reads a `.env` file and does not change `os.environ`. `yaml()`, `fingerprint()` and `describe()` (value, standard deviation, unit, citation, locator and source) show the record. Python reads the files and the environment; the text goes to the parser of the C library.

Each of `comoving_distance`, `luminosity_distance`, `angular_diameter_distance`, `distance_modulus`, `lookback_time`, `age`, `proper_kpc_per_arcsec`, `luminosity_erg_s`, `halo_radius_kpc`, `halo_mass_msun`, `halo_concentration` and `halo_multiplicity` takes `settings=`. With it, give the numbers only; the model is in the settings. A call without `settings=` gives the same bits as before.

```python
import pyrmathcosmo as pc

s = pc.Settings()
s.apply_yaml("cosmo:\n  parameters.h0: 70\n  parameters.om0: 0.3\n  include_radiation: 0\n")
print(f"h0 {s.parameters_h0} from {s.describe()['parameters.h0']['source']}")
print(f"comoving distance at z 1: {pc.comoving_distance(1.0, settings=s):.6f} Mpc")
```

Output:

```text
h0 70.0 from program
comoving distance at z 1: 3303.828806 Mpc
```

## Errors

`CosmoError` is the base class of the calculation errors. It is a subclass of `Exception`. It has three subclasses:

- `InvalidInputError` (status 1): an input is not valid. Correct the input that `name` gives.
- `NoValueError` (status 2): the inputs are valid, but there is no result.
- `NoConvergenceError` (status 3): an iteration reached its limit.

Each error has the fields `status`, `status_name`, `name` and `reason`. `name` is the model field or the function input that failed. A `dark_energy` input of an incorrect type causes `TypeError`. `LibraryNotFoundError` (an `OSError`) occurs only in a source checkout that cannot load the C library.

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
try:
    pc.redshift_at_age(model, 100.0)
except pc.NoValueError as error:
    print(error.status, error.status_name, repr(error.name), error.reason)
try:
    pc.redshift_at_age(model, 0.0)
except pc.CosmoError as error:
    print(error.status, error.status_name, repr(error.name), error.reason)
```

Output:

```text
2 no_value '' target is below the value at zero
1 invalid_input 'value' must be finite and greater than 0
```

Catch `CosmoError` to catch all three kinds.

## Number types

The same function name accepts several number types. Plain Python `float` inputs
keep the existing float result and bits. For example, with
`m = pyrmathcosmo.Cosmology.flat(70.0, 0.3)`,
`pyrmathcosmo.e_function(m, 0.0)` returns `1.0`.

Integers and `fractions.Fraction` inputs select the ratio form.
`pyrmathcosmo.e_function(m, 0)` and
`pyrmathcosmo.e_function(m, Fraction(0, 1))` both return `1.0`.
These cosmology formulas have rounded ratio results, so they return floats;
there is no exact-result formula in the current list. Exact results, when a
formula provides them, are represented by `Fraction`.
A float beside an integer or Fraction selects the plain calculation after
conversion. Each integer must be exactly representable as a float:
`2**53 + 1` raises `ValueError`. A Fraction is rounded once to float.
A zero denominator is rejected by `Fraction` with `ZeroDivisionError`.
`bool` is refused as a real argument.

When all real arguments are `numpy.float32`, the function selects its f32
calculation. After the caller imports numpy,
`pyrmathcosmo.e_function(m, numpy.float32(0))` returns `1.0`, a Python float
containing the f32 result. The package does not import numpy.
Existing names ending in `_f32` remain available. A finite input or output
outside the f32 range raises `ValueError`; for example,
`pyrmathcosmo.e_function_f32(m, 1e40)` is refused.
The luminosity and flux functions use the listed rounded f32 form, which
calculates in float and rounds the result once.

Forms marked `-` in `docs/number-forms.tsv` are absent. Model constructors,
model values, named-set structures, lists and batch arrays retain their present
binding types; dispatch does not add a new native allocation or unpack their
fields. Functions taking only a model keep their explicit `_f32` names because
there is no scalar input from which to select a precision.

The Rust settings helpers `settings::fraction` and `settings::cosmology` have no independent Python
function binding, so they have no f32 overload here. The settings functions
`settings::luminosity_erg_s_with`, `settings::halo_radius_kpc_with`,
`settings::halo_mass_msun_with`,
`settings::halo_concentration_with` and `settings::halo_multiplicity_with` use the existing Python
`settings=` overload of the name without `_with`. Those overloads accept checked
integer and Fraction scalars; they use the existing float settings structure and
have no separate f32 structure binding. The generator and coverage test check
every indexed form against the Python dispatch or these stated exceptions.


The current compiled wheel has fewer plain bindings than the ctypes source
package. It has no binding, and thus no number forms, for
`density::growth_factor`, `density::growth_rate`,
`power_spectrum::power_spectrum_eh98`, `power_spectrum::sigma8_from_amplitude`,
`power_spectrum::amplitude_from_sigma8`,
`recombination::recombination_redshift_hs96`, `recombination::drag_redshift_eh98`,
`transfer_eh98::transfer_eh98`, `transfer_eh98::transfer_eh98_nowiggle`,
`transverse::particle_horizon`, `transverse::sound_horizon`, and
`volume::comoving_volume_between`. Those functions have all indexed scalar forms
in the ctypes package. The wheel also has no `Settings` class, so the settings
forms described above require the ctypes package.

## Accuracy

The test suite compared the results with reference values. The reference values come from mpmath at 60 digits, with cross-checks that include SciPy and NumPy. It checks 62 entries: 31 functions in f64 and 31 in f32. It replays 8,687 rows in f64 and 8,677 rows in f32, with 282 rows for each type that must give an error.

The report gives the largest error as a multiple of the smallest step of the number type, scaled by the size of the test values. The largest error in f64 is 51.04 steps, for `differential_comoving_volume`. The largest error in f32 is 23.27 steps, for `comoving_volume`. These numbers are test measurements, not accuracy guarantees for the full domain.

Read the [validation report](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/validation-report.json).

## Uncertain numbers

Use this section when an input has an uncertainty. The plain calls above stay unchanged: a float gives
a float, with the same bits, signature and errors as before.

An uncertain input is any object with numeric `nominal` and `std_dev` attributes. The package imports no
uncertainty package. The plain call and the uncertain call, side by side:

```python
import pyrmathcosmo as pc


class Measured:
    """A small stand-in for any class with nominal and std_dev."""

    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev

    def __sub__(self, other):
        return Measured(self.nominal - other, self.std_dev)

    def __rmul__(self, factor):
        return Measured(factor * self.nominal, abs(factor) * self.std_dev)

    def __radd__(self, value):
        return Measured(value + self.nominal, self.std_dev)


model = pc.Cosmology.flat(70, 0.3)
print(pc.comoving_distance(model, 0.5))
result = pc.comoving_distance(model, Measured(0.5, 0.01))
print(result.nominal, result.std_dev)
```

Output:

```text
1888.6253959334058
1888.6253959334058 32.72708864659019
```

The result is `value + g * (x - x.nominal)`, built with the operators of your own class. `value` is the
plain result bit for bit and `g` is the derivative from the C library. A plain float among the inputs is
exact. An object may offer `covariance(other)`; the package then passes the correlations to C.
If an input is near a limit, `NearLimitWarning` (a `UserWarning`) names it. A bad `std_dev` raises
`CosmoError` with the name `std_dev`. `UnavailableError` marks an output without a usable value.
An array that holds an uncertain sample raises `TypeError`.

See the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Release notes

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### 0.1.1 (2026-12-11)

- First release of `pyrmathcosmo` on PyPI.
- It has all 31 functions, each with an `_f32` form, the `Cosmology` model and the error classes.
- It uses a compiled module that works with Python 3.11 and later.

Read the full [CHANGELOG.md](https://github.com/ricemath/ricemath-cosmo/blob/main/CHANGELOG.d/_frame.md).

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-cosmo/issues).

Not in this language: omega_matter_u, omega_matter_propagate, omega_dark_energy_u, omega_dark_energy_propagate, omega_photon_u, omega_photon_propagate, omega_neutrino_u, omega_neutrino_propagate, omega_curvature_u, omega_curvature_propagate, critical_density_u, critical_density_propagate, dark_energy_density_scale_u, dark_energy_density_scale_propagate, dark_energy_w_u, dark_energy_w_propagate, growth_factor_u, growth_factor_propagate, growth_rate_u, growth_rate_propagate, comoving_distance_u, comoving_distance_propagate, luminosity_distance_u, luminosity_distance_propagate, angular_diameter_distance_u, angular_diameter_distance_propagate, e_function_u, e_function_propagate, inv_e_function_u, inv_e_function_propagate, hubble_parameter_u, hubble_parameter_propagate, redshift_at_comoving_distance_u, redshift_at_comoving_distance_propagate, redshift_at_luminosity_distance_u, redshift_at_luminosity_distance_propagate, redshift_at_distance_modulus_u, redshift_at_distance_modulus_propagate, proper_kpc_per_arcmin_u, proper_kpc_per_arcmin_propagate, comoving_kpc_per_arcmin_u, comoving_kpc_per_arcmin_propagate, lookback_time_u, lookback_time_propagate, age_u, age_propagate, redshift_at_lookback_time_u, redshift_at_lookback_time_propagate, redshift_at_age_u, redshift_at_age_propagate, distance_modulus_u, distance_modulus_propagate, transfer_eh98_u, transfer_eh98_propagate, transfer_eh98_nowiggle_u, transfer_eh98_nowiggle_propagate, transverse_comoving_distance_u, transverse_comoving_distance_propagate, particle_horizon_u, particle_horizon_propagate, comoving_volume_u, comoving_volume_propagate, differential_comoving_volume_u, differential_comoving_volume_propagate, angular_diameter_distance_between_propagate, angular_diameter_distance_between_u, comoving_distance_between_propagate, comoving_distance_between_u, comoving_volume_between_propagate, comoving_volume_between_u., power_spectrum_eh98_u, power_spectrum_eh98_propagate, sigma8_from_amplitude_u, sigma8_from_amplitude_propagate, amplitude_from_sigma8_u, amplitude_from_sigma8_propagate, sound_horizon_u, sound_horizon_propagate

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

<!-- user-page -->
