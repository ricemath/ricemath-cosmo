# Halo functions (Rust)

## New signatures

In `halo` (all `<T: Float>`, re-exported at the crate root):
- `virial_overdensity_bn98(c: &Cosmology<T>, z: T) -> Result<T, Error>`
- `halo_radius_kpc(c, z, mass_msun, overdensity) -> Result<T, Error>`
- `halo_mass_msun(c, z, radius_kpc, overdensity) -> Result<T, Error>`
- `nfw_density_msun_kpc3(mass_msun, radius_kpc, concentration, r_kpc) -> Result<T, Error>`
- `nfw_enclosed_mass_msun(mass_msun, radius_kpc, concentration, r_kpc) -> Result<T, Error>`
- `nfw_circular_velocity_km_s(mass_msun, radius_kpc, concentration, r_kpc) -> Result<T, Error>`
- `nfw_potential_km2_s2(mass_msun, radius_kpc, concentration, r_kpc) -> Result<T, Error>`
- `nfw_convert_concentration(concentration, overdensity_from, overdensity_to) -> Result<T, Error>`

In `halo_relations` (the two functions are also re-exported at the crate root):
- `halo_concentration(relation: &ConcentrationRelation, mass_msun_per_h: T, z: T) -> Result<T, Error>`
- `halo_multiplicity(set: &MultiplicitySet, sigma: T, z: T) -> Result<T, Error>`
- `concentration_relation_keys()`, `concentration_relation(key)`, `multiplicity_set_keys()`, `multiplicity_set(key)`
- Types `HaloDefinition`, `ConcentrationForm`, `ConcentrationRelation`, `MultiplicitySet`; consts for the
  three concentration sets and `TINKER2008_TABLE2_DELTA200`.

## Accuracy

`tests/halo.rs` compares each function with `tests/data/halo.tsv` (made by `tools/oracle/gen_halo.py`, mpmath,
no shared code) for `f64` and `f32`, and checks the identities of the task text (18 pi^2, radius and mass round trip,
enclosed mass and speed at R, numerical derivatives, concentration round trip, pivot values).

## Left out, with the reason

- `_u` and `_propagate` forms of `halo_concentration` and `halo_multiplicity`, and of the NFW functions: not
  written in this task; a later row adds them (inputs only, not coefficient errors). `f32` is served by the
  generic `T: Float` signatures.
- The WebAssembly/JS and Excel add-in ports: later tasks (WebAssembly and Excel: COSMO-SETS-AND-HALOS-WASM-AND-EXCEL). The names are in the
  `Not in this language:` lines of those language pages.

## Languages

- Implemented: Rust, C (`capi/`), C# (`csharp/`), Java (`java/`), R (`r/`), MATLAB and Octave (`matlab/`), Go (`go/halo.go`, `go/halo_relations.go`), Ada (`ricemath_cosmo-halo`), Excel XLL (`excel-xll/`, the ten halo functions, without `_U` forms), Fortran (`ricemath_cosmo_halo`) and COBOL (`cobol/tests/halo.cob`). Go, Ada, Fortran and COBOL have tests against `tests/data/halo.tsv` and one invalid input.
- Every Rust function of `halo` and `halo_relations` (`virial_overdensity_bn98`, `halo_radius_kpc`, `halo_mass_msun`, `nfw_density_msun_kpc3`, `nfw_enclosed_mass_msun`, `nfw_circular_velocity_km_s`, `nfw_potential_km2_s2`, `nfw_convert_concentration`, `halo_concentration`, `halo_multiplicity`) has both `double` and `float` exports in C (`capi/include/ricemath_cosmo.h`) and bindings in C#, Java, R, and MATLAB/Octave, tested against `tests/data/halo.tsv`.
