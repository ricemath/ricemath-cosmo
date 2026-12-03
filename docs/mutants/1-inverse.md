Previously uncaught: 33; killed by this row: 32; equivalent: 1.

Locations refer to `src/inverse.rs`, function `solve_rising`; production lines are unchanged.
Private solver regressions are in its `#[cfg(test)]` module; public exact-mathematics
regressions are in `tests/mutants_1_inverse.rs`. No fixture values were added.

| Location | Equivalent mutation | Checkable reason |
| --- | --- | --- |
| 113:21 | `residual < 0` to `residual <= 0` | The immediately preceding `residual == 0` branch returns, so every value reaching this comparison gives the same Boolean result (including NaN). |

The following groups account for the other 32 originally surviving mutations.
The tests assert roots, returned endpoint bits, callback arguments or evaluation counts,
including the documented choice of the lower endpoint when residual magnitudes tie.

| Location | Mutations killed | Regression and observable difference |
| --- | --- | --- |
| 72:21 | `-` to `+`, `/` (2) | `mutation_exact_roots_and_work` detects changed initial residuals through root bounds and callback counts. |
| 74:14 | `<` to `<=` (1) | `mutation_exact_bracket_endpoint` requires exactly two evaluations for target 1. |
| 82:37 | `+` to `*` (1) | `mutation_exact_roots_and_work` requires the specified bracket endpoint 7 with three evaluations. |
| 92:15 | `-` to `+`, `/` (2) | `mutation_exact_roots_and_work` detects the changed bracket-width stopping condition through roots and callback counts. |
| 93:35 | `<=` to `>` (1) | `mutation_narrow_bracket_residual_tie` requires the lower endpoint bits for equal residual magnitudes. |
| 98:28,31,41 | `*` to `+`, `/`; delete unary `-`; denominator `-` to `+`, `/` (5) | `mutation_first_secant_and_residual` checks the half-log root and exactly three evaluations. |
| 100:26,30 | `%` to `+`, `/`; `!=` to `==` (3) | `mutation_exact_roots_and_work` checks evaluation counts across periodic bisection steps. |
| 100:35,55 | either `&&` to `||` (2) | The exact-root budgets and zero/full-width secant tests detect invalid secant acceptance. |
| 100:45 | `>` to `<`, `==`, `>=` (3) | `mutation_zero_secant_uses_bisection` requires an interior evaluation when the secant underflows to zero. |
| 100:65 | `<` to `<=`, `==`, `>` (3) | `mutation_full_width_secant_uses_bisection` requires an interior evaluation when the secant rounds to the upper endpoint. |
| 106:20 | `||` to `&&` (1) | `mutation_rounding_returns_nearest_endpoint` checks zero endpoint bits and exactly three evaluations after a rounded offset. |
| 117:26,29,37 | `==` to `!=`; delete unary `-`; `*` to `+`, `/` (4) | `mutation_exact_roots_and_work` detects changed low-side Illinois weighting through callback counts. |
| 118:20 | delete unary `-` (1) | `mutation_exact_roots_and_work` detects loss of the low-side history through callback counts. |
| 123:26,36 | `==` to `!=`; `*` to `+`, `/` (3) | `mutation_repeated_high_side_work` detects changed high-side weighting through callback counts. |

Timeout audit: the refinement loop has a 200-step limit; the preceding bracketing
`while` loop has **no iteration limit**. Its only internal exit is `hi == limit`.
The callback budgets in `mutation_bracket_limit_and_work` and
`mutation_exact_roots_and_work` catch stalled growth quickly. The former checks both
`f32` and `f64`: an identity callback reaches the exact cap in 22 evaluations,
returns that endpoint for a target at the cap, and reports `NoValue` above it.

| Location | Timeout mutation | Does an iteration limit stop it? |
| --- | --- | --- |
| 82:32 | `*` to `+` | No; growth becomes `hi + 7`, which eventually reaches the value cap in f64 after roughly 143 billion iterations, while f32 can round the increment away and stall indefinitely. |
| 82:32 | `*` to `/` | No; growth becomes `4 / hi + 3`, which remains bounded near 4 and never reaches the search limit for an unattainable target. |
| 82:37 | `+` to `-` | No; growth becomes `4 * hi - 3`, leaving the initial `hi = 1` fixed forever for a target above `f(1)`. |

These unbounded paths belong to mutated growth expressions, not the original growth
rule; no production-code defect or production change is claimed by this row.

Both cargo-mutants 27.1.0 runs with the requested filter test 86 mutants: 78 caught, seven unviable, one missed, zero timeouts.
The sole missed mutation is the equivalent `113:21` comparison above; all 32 targeted non-equivalent survivors and all three former timeout mutations are caught.
The nine private solver regressions and two public regressions pass in default and no-default-features modes, each suite in less than one second; the private regressions also pass under ARM64 emulation.
`tools/gate.sh` exits 0 with final line `GATE GREEN`; tool caches use writable paths under `target/`.
