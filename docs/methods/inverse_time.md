# Methods: inverse_time

Both functions use `solve_rising` of `docs/methods/inverse.md`.

## redshift_at_lookback_time
Definition: `z` with `lookback_time(c, z) = value`. `value` finite and at least 0. The lookback time rises with `z`.

## redshift_at_age
Definition: `z` with `age(c, z) = value`. The age falls with `z`, so the solver gets the function `-age(z)` and the target `-value`. `value` finite and above 0.
