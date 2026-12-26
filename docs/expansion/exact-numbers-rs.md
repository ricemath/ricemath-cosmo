# Exact numbers of the new functions (Rust)

## Scope

`tools/exact_scope.txt` lists `src/parameter_sets.rs`, `src/constants.rs`, `src/halo.rs`,
`src/halo_relations.rs`, `src/settings.rs` and `src/config.rs`. The three expansion notes of the earlier
rows name no other new file of `src/`, and no file that was in the library before got new functions.
`tools/check_exact_numbers.py` runs in `tools/gate.sh` (self-test first, then the check, before the cargo steps).

## Changed literals and marks

- `src/constants.rs`: `SPEED_OF_LIGHT_KM_S` was `299_792.458`; it is now `299_792_458.0 / 1000.0` (one division,
  the same `f64`). `GRAVITATIONAL_CONSTANT` is `// cited:` (CODATA 2018, a measured number). `BOLTZMANN_CONSTANT`
  and `PLANCK_CONSTANT` are `// cited:` (the SI definition, all digits). `STEFAN_BOLTZMANN_CONSTANT`,
  `HUBBLE_TIME_GYR_KM_S_MPC`, `CRITICAL_DENSITY_KG_M3_PER_H2`, `PHOTON_DENSITY_H2_PER_K4`,
  `NEUTRINO_DENSITY_PER_PHOTON_DENSITY` and `ARCMINUTE_RAD` keep their one 17-digit constant; each has an
  `// exact-ok:` mark that gives the formula.
- `src/halo.rs`: the series limit `0.1` has `// exact-ok:` (a limit of an algorithm, not a number of a formula).
- `src/halo_relations.rs`: each fitted coefficient of Duffy et al. 2008, Dutton and Maccio 2014 and Tinker et al.
  2008 has `// cited:` with its source. The exponent `-0.010675628652295906` of `TINKER2008_TABLE2_DELTA200`
  is in an `exact-ok-begin` block with its formula `-10^(-(0.75 / log10(200/75))^1.2)`.
- `src/parameter_sets.rs`: each set is in a `cited-begin` block (the survey values, the temperature, `N_eff` and
  the neutrino mass sum are numbers that a paper gives).
- `src/settings.rs`, `src/config.rs`: no decimal literal needed a mark.

## Results that changed in the last bit

None. Each changed literal gives the same `f64` as before; the `f32` constants of the halo code are unchanged.
The tests need no new tolerance.

## Oracle

`tools/oracle/` needed no change: no exact number there is a rounded decimal that this row has to change, and the
fixtures are as they were.

## Config text fractions

- `settings::fraction(num, den) -> Option<f64>` (`const fn`), `Settings::set_fraction(key, num, den)`.
- The numeric key of the tests is `parameters.h0` (and `parameters.h0_sd`), in `tests/exact_fractions.rs`.
- The `.yml` scanner accepts `/` (and a space) in an unquoted value that has a `/`, so that the number check gives
  `BadNumber` (`1 / 3`) and not `BadSyntax`. A text without `/` gives the same result as before.
- `yaml()` writes `p/q` for a value with no standard deviation (or 0) when the value is not an integer, its shortest
  decimal text has more than 15 significant digits, and a fraction with `q` of at most 100000 gives the same `f64`
  (the smallest such `q`). The tests: 1/3 and 743/336 are written as fractions, 0.1 as a decimal.

## Not done

Nothing of the task text is left open. The whole gate was not run whole in this session; its Rust, check and test
steps that touch these files were.
