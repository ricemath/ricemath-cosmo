# RiceMath Cosmo C library

Build with `cargo build --offline --locked --release -p ricemath-cosmo-capi`.
Include `ricemath_cosmo.h` and link the resulting library.
The [C API page](../docs/c-api.md) documents model setup and error details.

## Number types

The plain calls use `double`. Native `_f32` calls use `float` and
`rm_cosmo_params_f32`. The rounded `_f32` calls for `luminosity_erg_s`,
`flux_erg_s_cm2` and `band_luminosity_erg_s` keep `rm_cosmo_params`, as the
model structure in their Rust forms does. Settings calls keep the caller's
opaque settings block. These forms need no allocation.

`_ratio` takes `rm_ratio { int64_t num; int64_t den; }` for each scalar real
input. A zero denominator is an error. Negative denominators are accepted.
The shared [number-form index](../docs/number-forms.tsv) marks all current C ratio
results as rounded: they return `double`, with each input ratio rounded once.
An exact result would use `rm_ratio` and must fit its two signed 64-bit fields.

`_i64` takes `int64_t` for each scalar real input and has the same output as
`_ratio`. Use this form to pass integers: C converts `int64_t` to `double`
without a message, including above 2^53. The checked form rejects an integer
that `double` cannot hold exactly. An `int32_t` enters `_i64` without loss.
A ratio that reduces to such an integer is also rejected. An error leaves
the output unchanged and writes the usual caller-owned error detail.

For a flat Lambda model with `h0 = 70` and `om0 = 0.3`, at redshift zero:

```c
/* p is rm_cosmo_params; p32 holds the same model as rm_cosmo_params_f32. */
double value;
float single;
rm_ratio zero = {0, 1};
rm_cosmo_e_function(&p, 0.0, &value, NULL);        /* value = 1 */
rm_cosmo_e_function_f32(&p32, 0.0f, &single, NULL); /* single = 1 */
rm_cosmo_e_function_ratio(&p, zero, &value, NULL); /* value = 1 */
rm_cosmo_e_function_i64(&p, INT64_C(0), &value, NULL); /* value = 1 */
```

The index uses `-` where a form does not exist. In particular, `hubble_time`
and `hubble_distance` have no ratio or integer form because their model
structure has no scalar real parameter. Batch functions have no such forms:
their result is an array, and the present C binding has no batch call.
The [C exceptions table](../docs/c-number-form-exceptions.md) names the other absent
forms and the reason for each. A function with a structure or array keeps
its present representation; the library allocates no conversion buffer.

