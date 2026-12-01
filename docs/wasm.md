# WebAssembly module and JavaScript wrapper

The `wasm/` crate exposes the model and all 31 functions through a plain C ABI with no imports or host callbacks.
It provides f64 and f32 calls without wasm-bindgen, wasm-pack, or npm.

## Status

| Part | Content | Status |
| --- | --- | --- |
| 1 | Crate wasm/: call exports for the model and all 31 functions | done |
| 2 | JavaScript wrapper wasm/js/ with types | planned |
| 3 | Gate step: build, types check, fixture replay under Node with equal bits | planned |
| 4 | Document, Node example, README | planned |

## Module ABI

All addresses are u32 byte offsets in exported linear `memory`; strings end with a zero byte.
One instance is for one thread. A Rust panic traps. The module allocates its lists.

| Export | Arguments | Result |
| --- | --- | --- |
| rm_cosmo_wasm_args | count: u32 | u32 address of count zeroed f64 slots |
| rm_cosmo_wasm_call | function: u32 | i32 status, f64 computation |
| rm_cosmo_wasm_call_f32 | function: u32 | i32 status, f32 computation |
| rm_cosmo_wasm_result_ptr | none | u32 address of f64 results |
| rm_cosmo_wasm_result_len | none | u32 result count |
| rm_cosmo_wasm_error_ptr | none | u32 address of last error record |
| rm_cosmo_wasm_function_count | none | u32, 32 |
| rm_cosmo_wasm_function_name | function: u32 | u32 string address; 0 for unknown number |
| rm_cosmo_wasm_status_name | status: i32 | u32 string address; unknown codes give `unknown` |
| rm_cosmo_wasm_version | none | u32 core version string address |

Call `args(count)`, then write the input list, then call `call(number)` or `call_f32(number)`.
Every list begins with nine f64 values: `kind, dark_energy, h0, om0, ode0, t_cmb0, n_eff, w0, wa`.
`kind` is 0 for flat or 1 for curved; `dark_energy` is 0 for Lambda, 1 for constant w, or 2 for w0wa.
Both codes must be whole numbers from 0 to 255; unsupported integral codes give core invalid-input errors.
Flat models derive `ode0`; Lambda ignores `w0, wa`, and constant w ignores `wa`.
The f32 call rounds each floating input to f32 and widens each result exactly to f64.
On success read `result_len()` f64 slots at `result_ptr()`; on failure the results are empty.
Read `error_ptr()` for the last call's record, which is all zero on success.
Argument addresses last until the next `args` call; results last until the next call.
The error address lasts for the instance; metadata strings are static.
Allocation may grow memory: recreate JavaScript memory views after calls that allocate.

The error record is 128 bytes: signed i32 status at byte 0, zero-terminated 28-byte name at byte 4,
and zero-terminated 96-byte reason at byte 32. Text is truncated to leave a final zero byte.
Status codes are 0 `ok`, 1 `invalid_input`, 2 `no_value`, 3 `no_convergence`, 4 `null_pointer`,
5 `panic`, 6 `unknown_error`, and 100 `bad_call`. Codes 4 and 5 belong to the shared C ABI;
these scalar exports accept no host pointers and a Rust panic traps instead of returning 5.
Unknown numbers, incorrect counts, and malformed code encodings return 100 with a reason.

The following arguments follow the nine model values. Units follow the core API: Mpc, Gyr,
kg/m^3, Mpc^3, Mpc^3/sr, kpc/arcmin, and magnitudes as appropriate; redshifts are dimensionless.

| Number | Function | Extra arguments | Results |
| --- | --- | --- | --- |
| 0 | model | none | h0, om0, ode0, ogamma0, onu0, or0, ok0, flat (1 or 0) |
| 1 | age | z | age |
| 2 | angular_diameter_distance | z | angular_diameter_distance |
| 3 | angular_diameter_distance_between | z1, z2 | angular_diameter_distance_between |
| 4 | comoving_distance | z | comoving_distance |
| 5 | comoving_distance_between | z1, z2 | comoving_distance_between |
| 6 | comoving_kpc_per_arcmin | z | comoving_kpc_per_arcmin |
| 7 | comoving_volume | z | comoving_volume |
| 8 | critical_density | z | critical_density |
| 9 | dark_energy_density_scale | z | dark_energy_density_scale |
| 10 | dark_energy_w | z | dark_energy_w |
| 11 | differential_comoving_volume | z | differential_comoving_volume |
| 12 | distance_modulus | z | distance_modulus |
| 13 | e_function | z | e_function |
| 14 | hubble_distance | none | hubble_distance |
| 15 | hubble_parameter | z | hubble_parameter |
| 16 | hubble_time | none | hubble_time |
| 17 | inv_e_function | z | inv_e_function |
| 18 | lookback_time | z | lookback_time |
| 19 | luminosity_distance | z | luminosity_distance |
| 20 | omega_curvature | z | omega_curvature |
| 21 | omega_dark_energy | z | omega_dark_energy |
| 22 | omega_matter | z | omega_matter |
| 23 | omega_neutrino | z | omega_neutrino |
| 24 | omega_photon | z | omega_photon |
| 25 | proper_kpc_per_arcmin | z | proper_kpc_per_arcmin |
| 26 | transverse_comoving_distance | z | transverse_comoving_distance |
| 27 | redshift_at_age | value | redshift |
| 28 | redshift_at_comoving_distance | value | redshift |
| 29 | redshift_at_distance_modulus | value | redshift |
| 30 | redshift_at_lookback_time | value | redshift |
| 31 | redshift_at_luminosity_distance | value | redshift |
