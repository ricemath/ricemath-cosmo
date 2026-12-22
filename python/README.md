# pyrmathcosmo

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md <<cut 1485 chars by kit>>

`ricemath-cosmo` is a library that does the maths of the expanding universe. You give it a model of the universe and the redshift of a far object. It tells you how far away the object is, how old its light is and how big it looks. Astronome <<cut 339 chars by kit>>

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

Read the [install guide](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/r <<cut 200 chars by kit>>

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

Each function takes a `Cosmology` as its first input. Each function also has an `_f32` form (for example `age_f32`) that calculates in single precision. `z`, `z1` and `z2` are redshifts. Mpc is a megaparsec, and Gyr is one billion years. Ea <<cut 42 chars by kit>>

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

Every function needs a model of the universe, so the model functions come first. The dark energy is `Lambda()` (a constant), `ConstantW(w)` or `W0Wa(w0, wa)`. The radiation of the model comes from `t_cmb0` (K) and `n_eff` (a count). Use 2.7 <<cut 30 chars by kit>>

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

- **Result:** A `ModelValues` object with these fields: `h0` (km/s/Mpc, the expansion rate today), `om0` (matter share), `ode0` (dark energy share), `ogamma0` (photon share), `onu0` (neutrino share), `or0` (radiation share, the sum of the p <<cut 135 chars by kit>>
- **Errors:** None. The model is checked when you make it.
- **Example:**

```python
import pyrmathcosmo as pc

model = pc.Cosmology.flat(67.5, 0.31, t_cmb0=2.725, n_eff=3.046)
values = pc.model_values(model)
pr
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 49963 bytes)
