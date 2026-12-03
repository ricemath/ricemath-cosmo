Previously missed: 23; killed by this row: 19; equivalent: 4.

The locations below use the original packet line numbers, with current function names to
identify the expressions after documentation changes. Production code is unchanged.

## Equivalent mutants

| Location | Mutation | Code fact that makes the mutation equivalent |
|---|---|---|
| `src/time.rs:89`, `lookback_time` (`p > ZERO`) | `>` to `>=` | At zero `p`, division gives infinity or NaN, and `integrate` returns the same `NoValue` with the same reason before using either nonfinite result. |
| `src/time.rs:143`, `age` (`p > ZERO`) | `>` to `>=` | At zero `p`, division gives infinity or NaN, and `integrate` returns the same `NoValue` with the same reason before using either nonfinite result. |
| `src/volume.rs:52`, `volume_factor` (termination threshold) | final `*` to `/` | Both thresholds stop only after the current term has been added, and all further terms round away because `abs(v) <= 4`, `0.81 < sum < 1.23`, and the next-term ratio is at most `4/42`. |
| `src/volume.rs:57`, `volume_factor` (`v > four`) | `>` to `>=` | The preceding `abs(v) <= four` branch already handles `v == four`, so equality cannot reach this comparison. |

For the series threshold, both versions add terms in the same order up to the earlier
stop. The larger threshold is less than `0.31 * EPSILON`; the next term is less than
`0.03 * EPSILON`, below half an ulp throughout the stated sum range. Later terms shrink
further, so every omitted addition leaves the stored sum unchanged.

## Killed mutants and tests

Tests in `src/` are inside existing `#[cfg(test)]` modules. Public API regressions are in
`tests/mutants_2_integrate_time.rs`. Controlled rule samples use `Cell` through the
integrator's `Fn` interface to isolate acceptance and finite-value boundaries; they do
not reproduce the integration formula or supply reference fixture values.

| Original location | Mutation | Regression |
|---|---|---|
| `density.rs:31`, `scaled` | `>` to `>=` | `zero_expansion_density_reports_the_domain_error` checks the exact public error. |
| `distance.rs:32`, `comoving_integrand` | `>` to `>=` | `zero_expansion_integrand_is_nan` distinguishes NaN from infinity at exact zero expansion. |
| `integrate.rs:68`, width | `-` to `+` | `absolute_budget_accepts_equality_and_rejects_twice_the_budget` checks equality on a translated interval. |
| `integrate.rs:69`, stack capacity | `+` to `*` | `singular_endpoint_stops_at_the_exact_stack_capacity` checks 504 evaluations. |
| `integrate.rs:69`, stack capacity | `+` to `-` | `singular_endpoint_stops_at_the_exact_stack_capacity` checks 504 evaluations. |
| `integrate.rs:82`, finite checks | `||` to `&&` | `nonfinite_whole_or_halves_is_rejected_before_refinement` checks each rule separately. |
| `integrate.rs:92`, local width | `-` to `+` | `absolute_budget_accepts_equality_and_rejects_twice_the_budget` rejects twice the absolute budget. |
| `integrate.rs:96`, capacity expression | `+` to `*` | `singular_endpoint_stops_at_the_exact_stack_capacity` checks 504 evaluations. |
| `integrate.rs:96`, capacity comparison | `>` to `==` | `singular_endpoint_stops_at_the_exact_stack_capacity` checks 504 evaluations. |
| `integrate.rs:96`, capacity comparison | `>` to `>=` | `singular_endpoint_stops_at_the_exact_stack_capacity` checks 504 evaluations. |
| `integrate.rs:96`, column 64 | `||` to `&&` | `adjacent_endpoints_stop_before_another_bisection` checks both midpoint rounding directions. |
| `integrate.rs:96`, column 74 | `||` to `&&` | `adjacent_endpoints_stop_before_another_bisection` checks both midpoint rounding directions. |
| `model.rs:105`, `checked_radiation` | `+` to `*` | `radiation_validation_accepts_large_finite_components` accepts a finite sum whose product overflows. |
| `model.rs:105`, `checked_radiation` | `+` to `-` | `radiation_validation_rejects_overflow_of_the_sum` rejects two finite components whose sum overflows. |
| `time.rs:128`, early equation of state | `+` to `*` | `pure_dark_energy_age_checks_the_early_equation_of_state` checks `w0 + wa == -1`. |
| `time.rs:128`, early equation of state | `+` to `-` | `pure_dark_energy_age_checks_the_early_equation_of_state` checks `w0 + wa == -1`. |
| `time.rs:133`, dark energy density | `==` to `!=` | `pure_dark_energy_age_checks_the_early_equation_of_state` checks a finite pressureless age. |
| `time.rs:133`, early-w boundary | delete unary `-` | `pure_dark_energy_age_checks_the_early_equation_of_state` checks a finite pressureless age. |
| `volume.rs:122`, `differential_comoving_volume` | `>` to `>=` | `zero_expansion_volume_reports_the_domain_error` checks the exact public error. |

`oscillations_stop_at_the_interval_limit` additionally checks the 2000-interval cap
with exactly 32008 evaluations. Every new test completes in less than one second.

## Timeout analysis

`src/integrate.rs:76`, `integrate`, `len -= 1` to `len /= 1` can run without an
iteration limit that stops it. The initial `len` remains one, so the unused zero-width
stack entry at index one is sampled repeatedly. Accepted intervals execute `continue`
before the `MAX_INTERVALS` guard. The counter therefore does not bound this path.
The original decrement removes each pending interval and does not have this defect.
No production fix is made in this test-only row.

## Validation

cargo-mutants 27.1.0 is available. Mutation runs use two workers and two jobserver tasks
to honor the repository CPU limit. The shared `/tmp` filesystem ran out of space during
an initial attempt; subsequent runs use `TMPDIR` beneath ignored `target/` and disable
debug information for smaller build artifacts. The listed timeout is kept separate
from the 23 previously missed mutants.

The final targeted run examined exactly the 23 packet mutations: 19 caught and
exactly the four equivalent mutations above missed (27 seconds total).
Full-suite mutation attempts timed out in the existing lint-standard self-test or
rustdoc during the unmutated baseline; the project gate runs those checks separately.

The final focused test command is `cargo test --offline --locked -j 2 -p
ricemath-cosmo --lib --test mutants_2_integrate_time`: 39 library tests and three
integration tests pass, with the library suite finishing in 0.21 seconds.

`tools/gate.sh` exits zero and ends with `GATE GREEN`. Its successful invocation uses
`XDG_CACHE_HOME="$PWD/target/tool-cache"` and
`GOLANGCI_LINT_CACHE="$PWD/target/tool-cache/golangci-lint"` because the default
staticcheck cache is read-only. This includes std/no_std Rust tests, cross-target
checks, C and WebAssembly fixture replay, and Go, Python and Perl checks.
