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
function (none for `hubble_time` and `hubble_distance`); then `out`; then the optional `detail` pointer. Each function returns an `int32_t`
status.

```text
int32_t rm_cosmo_age(const rm_cosmo_params *params, double z, double *out, rm_cosmo_error_detail *detail);
int32_t rm_cosmo_age_f32(const rm_cosmo_params_f32 *params, float z, float *out, rm_cosmo_error_detail *detail);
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
code 257: kind `RM_COSMO_INVALID_INPUT` at argument `params`. An unknown model kind or dark energy
code gives the same code. The detail struct identifies the invalid field within `params`.

## The model values: `rm_cosmo_model_values`

`rm_cosmo_model(params, out, detail)` and `rm_cosmo_model_f32` write the values of the built model. They are not
among the 33 functions of the table below. The f32 struct is `rm_cosmo_model_values_f32`.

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

| `density` | `growth_factor` | `z` | dimensionless, normalized to 1 at z=0 |
| `density` | `growth_rate` | `z` | dimensionless logarithmic growth rate |
| `transverse` | `particle_horizon` | `z` | Mpc |
| `transverse` | `sound_horizon` | `ob0`, `z` | Mpc |
| `volume` | `comoving_volume_between` | `z1`, `z2` | Mpc^3 |

Growth requires Lambda dark energy, no radiation and positive matter.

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
- Null: a null `params` or `out` gives kind `RM_COSMO_NULL_POINTER` with its position. A pointer that is not null must be valid
  for the read or the write.
- Panic: a panic in the calculation is caught at the boundary and gives `RM_COSMO_PANIC`.
- Thread: there is no stored error state. Decode a code on any thread.

## Error codes

A computing function returns 0 on success, otherwise `kind + 256 * (position + 1)`.
The position is zero-based among all C arguments, including output pointers. With no applicable
argument the position part is 0 and the code is the kind alone. The same rules apply to `_f32`.

| Function shape | Argument positions |
|---|---|
| `model`, `hubble_time`, `hubble_distance` | `params` 0, `out` 1 |
| One redshift | `params` 0, `z` 1, `out` 2 |
| Five `redshift_at_*` functions | `params` 0, `value` 1, `out` 2 |
| Two redshifts | `params` 0, `z1` 1, `z2` 2, `out` 3 |

The core names `kind`, `dark_energy`, `h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w`, `w0`
and `wa` all alias `params`. Any other name absent from the C argument list has no position.
The optional detail struct gives the original field name and reason text.
Null checks keep their order: `params` before `out`. A null pointer gives kind 4 and its position;
a panic gives 5 and an unknown core error gives 6, both without a position.

Use `rm_cosmo_error_kind(code)` (`code & 255`) and `rm_cosmo_error_kind_name(code)` to decode
the kind and its static name. If `code >> 8` is nonzero, `(code >> 8) - 1` is the argument position.
For example, 513 means invalid input at argument 1. The library stores no error state, so another
call cannot change this information and a code can be passed to another thread for decoding.
`rm_cosmo_status_name` continues to accept a kind, rather than an encoded code.

## Error details

All 68 computing functions take `rm_cosmo_error_detail *detail` as their last argument.
`NULL` is allowed and never changes the returned code. The four functions without this
argument are `rm_cosmo_version`, `rm_cosmo_status_name`, `rm_cosmo_error_kind` and
`rm_cosmo_error_kind_name`.

The struct is shared by both precisions and has size 208 bytes:

| Field | Type | Byte offset |
|---|---|---:|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`code` equals the returned code. Each numeric payload is valid only when its bit in
`set` is set: `RM_COSMO_DETAIL_EXPECTED = 1`, `RM_COSMO_DETAIL_FOUND = 2`,
`RM_COSMO_DETAIL_INDEX = 4`, `RM_COSMO_DETAIL_EXPECTED_VALUE = 8` and
`RM_COSMO_DETAIL_FOUND_VALUE = 16`. No cosmology error currently sets any of these bits.

`field` is the core name before the alias rule: a bad model field gives the position of
`params` in the code, and `h0`, `om0` or the other field name in `field`.
`field` and `reason` are UTF-8 texts terminated by a zero byte; long texts are truncated
at a UTF-8 boundary. A successful call clears every byte of the struct.

The library writes the entire struct after the protected call and after writing `out`
on success, then returns the code. It never reads the struct, so no initialization is
needed. Supply one aligned, writable struct per call in progress; it must not overlap
another argument. The library stores no error state.

## Example

[`capi/examples/example.c`](../capi/examples/example.c) uses the flat model `h0 = 70`, `om0 = 0.3`, lambda,
`t_cmb0 = 2.725`, `n_eff = 3.046`. The gate builds it with the static and with the shared library and
compares each output with the block below.

<!-- expected output of capi/examples/example.c -->
```text
model: ode0 0.699914680948442, or0 8.53190515584357e-05, ok0 0
luminosity distance at z 1: 6607.05237686707 Mpc
age at z 0: 13.4616971036152 Gyr
distance modulus at z 0.1: 38.3151855031058 mag
redshift at that luminosity distance: 1
f32 luminosity distance at z 1: 6607.05 Mpc
distance modulus at z 0: status 2 (no_value): the luminosity distance is not greater than 0
```
