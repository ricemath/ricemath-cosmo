# The C library

## What it is

The C library `capi/` is a thin layer over the Rust crate `ricemath-cosmo`. It has no formula of its own:
each function builds the model from a C struct and calls the Rust function, so each result has the bits of
the Rust result. The header is [`capi/include/ricemath_cosmo.h`](../capi/include/ricemath_cosmo.h). The
library is not published.

## Build

```sh
cargo build --release -p ricemath-cosmo-capi
```

This makes the static library `target/release/libricemath_cosmo_capi.a` and the shared library in
`target/release`. A `no_std` build of the C library is not made yet.

## Compile and link on Linux

Run these commands in the repository root. With the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_cosmo_capi.a -ldl -lpthread -lm -o prog
./prog
```

With the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_cosmo_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

## Names and arguments

The f64 function is `rm_cosmo_<function>`, where `<function>` is the name of the Rust function. The f32
function has the suffix `_f32`; it takes `rm_cosmo_params_f32` and `float`. The arguments are, in this
order: `params`; then the redshift `z`, the two redshifts `z1` and `z2`, or the `value` of the Rust
function (none for `hubble_time` and `hubble_distance`); then `out`. Each function returns an `int32_t`
status.

```text
int32_t rm_cosmo_age(const rm_cosmo_params *params, double z, double *out);
int32_t rm_cosmo_age_f32(const rm_cosmo_params_f32 *params, float z, float *out);
```

## The model: `rm_cosmo_params`

`rm_cosmo_params_f32` has the same fields with `float` in place of `double`.

| Field | Type | Meaning | Which models read it |
|---|---|---|---|
| `h0` | `double` | Hubble constant, km/s/Mpc | all |
| `om0` | `double` | matter density parameter today | all |
| `ode0` | `double` | dark energy density parameter today | curved only (a flat model derives it) |
| `t_cmb0` | `double` | temperature of the cosmic microwave background today, K | all |
| `n_eff` | `double` | effective number of massless neutrino species | all |
| `w0` | `double` | the constant `w`, or `w0` | constant w, and w0 and wa |
| `wa` | `double` | the change `wa` | w0 and wa only |
| `kind` | `int32_t` | kind code | all |
| `dark_energy` | `int32_t` | dark energy code | all |

| Kind code | Value | Model |
|---|---:|---|
| `RM_COSMO_KIND_FLAT` | 0 | flat |
| `RM_COSMO_KIND_CURVED` | 1 | curved, with a given `ode0` |

| Dark energy code | Value | Dark energy |
|---|---:|---|
| `RM_COSMO_DE_LAMBDA` | 0 | cosmological constant |
| `RM_COSMO_DE_CONSTANT_W` | 1 | constant `w`, given in `w0` |
| `RM_COSMO_DE_W0WA` | 2 | `w0` and `wa` |

Each call builds the model again from `params`; the library keeps no model. An invalid model gives
`RM_COSMO_INVALID_INPUT`: the `InvalidInput` of the Rust constructor, with the input name. An unknown code
gives the same status with the name `kind` or `dark_energy`.

## The model values: `rm_cosmo_model_values`

`rm_cosmo_model(params, out)` and `rm_cosmo_model_f32` write the values of the built model. They are not
among the 31 functions of the table below. The f32 struct is `rm_cosmo_model_values_f32`.

| Field | Type | Meaning |
|---|---|---|
| `h0` | `double` | Hubble constant, km/s/Mpc |
| `om0` | `double` | matter density parameter |
| `ode0` | `double` | dark energy density parameter |
| `ogamma0` | `double` | photon density parameter |
| `onu0` | `double` | neutrino density parameter |
| `or0` | `double` | radiation density parameter |
| `ok0` | `double` | curvature density parameter |
| `flat` | `int32_t` | 1 for a flat model, else 0 |

## Functions

Each name in the table stands for `rm_cosmo_<name>` and `rm_cosmo_<name>_f32`.

| Module | Function | Arguments between `params` and `out` | Unit of the result |
|---|---|---|---|
| `hubble` | `e_function` | `z` | dimensionless |
| `hubble` | `inv_e_function` | `z` | dimensionless |
| `hubble` | `hubble_parameter` | `z` | km/s/Mpc |
| `distance` | `comoving_distance` | `z` | Mpc |
| `distance` | `luminosity_distance` | `z` | Mpc |
| `distance` | `angular_diameter_distance` | `z` | Mpc |
| `density` | `omega_matter` | `z` | dimensionless |
| `density` | `omega_dark_energy` | `z` | dimensionless |
| `density` | `omega_photon` | `z` | dimensionless |
| `density` | `omega_neutrino` | `z` | dimensionless |
| `density` | `omega_curvature` | `z` | dimensionless |
| `density` | `dark_energy_density_scale` | `z` | dimensionless |
| `density` | `dark_energy_w` | `z` | dimensionless |
| `density` | `critical_density` | `z` | kg/m^3 |
| `time` | `hubble_time` | none | Gyr |
| `time` | `lookback_time` | `z` | Gyr |
| `time` | `age` | `z` | Gyr |
| `transverse` | `hubble_distance` | none | Mpc |
| `transverse` | `transverse_comoving_distance` | `z` | Mpc |
| `transverse` | `comoving_distance_between` | `z1`, `z2` | Mpc |
| `transverse` | `angular_diameter_distance_between` | `z1`, `z2` | Mpc |
| `volume` | `comoving_volume` | `z` | Mpc^3 |
| `volume` | `differential_comoving_volume` | `z` | Mpc^3 per unit redshift per steradian |
| `scale` | `distance_modulus` | `z` | magnitudes |
| `scale` | `proper_kpc_per_arcmin` | `z` | kpc per arcminute |
| `scale` | `comoving_kpc_per_arcmin` | `z` | kpc per arcminute |
| `inverse` | `redshift_at_comoving_distance` | `value` (Mpc) | redshift, dimensionless |
| `inverse` | `redshift_at_luminosity_distance` | `value` (Mpc) | redshift, dimensionless |
| `inverse` | `redshift_at_distance_modulus` | `value` (magnitudes) | redshift, dimensionless |
| `inverse_time` | `redshift_at_lookback_time` | `value` (Gyr) | redshift, dimensionless |
| `inverse_time` | `redshift_at_age` | `value` (Gyr) | redshift, dimensionless |

## Status codes

| Code | Name in C | Text of `rm_cosmo_status_name` | Meaning |
|---:|---|---|---|
| 0 | `RM_COSMO_OK` | `ok` | the call succeeded |
| 1 | `RM_COSMO_INVALID_INPUT` | `invalid_input` | an input is not valid |
| 2 | `RM_COSMO_NO_VALUE` | `no_value` | the quantity has no value there |
| 3 | `RM_COSMO_NO_CONVERGENCE` | `no_convergence` | an iteration did not converge |
| 4 | `RM_COSMO_NULL_POINTER` | `null_pointer` | a pointer argument is null |
| 5 | `RM_COSMO_PANIC` | `panic` | the library panicked |
| 6 | `RM_COSMO_UNKNOWN_ERROR` | `unknown_error` | an error this version does not know |

`rm_cosmo_status_name` gives `unknown` for any other number. It and `rm_cosmo_version` return static
strings; do not free them.

## Output, null, panic and thread rules

- Output: status 0 writes `*out`. Another status does not write it.
- Null: a null `params` or `out` gives `RM_COSMO_NULL_POINTER`. A pointer that is not null must be valid
  for the read or the write.
- Panic: a panic in the calculation is caught at the boundary and gives `RM_COSMO_PANIC`.
- Thread: there is no shared state between threads. Each thread has its own error record.

## The error record

`int32_t rm_cosmo_last_error(rm_cosmo_error *out);` copies the record of the last model or value function
that the calling thread called. It does not change the record. It returns 0, or 4 when `out` is null.

| Field | Type | Content |
|---|---|---|
| `status` | `int32_t` | the status of that call |
| `name` | `char[28]` | the name of the input or of the null argument, or empty; cut at 27 bytes |
| `reason` | `char[96]` | the reason, or empty; cut at 95 bytes |

Each text ends with a 0 byte. A call that succeeds sets the status 0 and empty texts. Invalid input has a
name and a reason; no value and no convergence have a reason only; a null pointer has a name only.

## Example

[`capi/examples/example.c`](../capi/examples/example.c) uses the flat model `h0 = 70`, `om0 = 0.3`, lambda,
`t_cmb0 = 2.725`, `n_eff = 3.046`. The gate builds it with the static and with the shared library and
compares each output with the block below.

<!-- expected output of capi/examples/example.c -->
```text
model: ode0 0.699914680948442, or0 8.53190515584357e-05, ok0 0
luminosity distance at z 1: 6607.05237686707 Mpc
age at z 0: 13.4616971036153 Gyr
distance modulus at z 0.1: 38.3151855031058 mag
redshift at that luminosity distance: 1
f32 luminosity distance at z 1: 6607.05 Mpc
distance modulus at z 0: status 2 (no_value): the luminosity distance is not greater than 0
```
