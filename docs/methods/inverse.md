# Methods: inverse

The three functions find the redshift `z >= 0` at which a rising function `f(z)` has the given value. The shared solver `solve_rising` works in this order:
1. `f0 = f(0)`. A target below `f0` gives `NoValue`; a target equal to `f0` gives 0.
2. Bracket: `lo = 0`, `hi = 1`; while `f(hi) < target`: at the search limit `1e12` return `NoValue`, else `lo = hi` and `hi = min(4 hi + 3, 1e12)` (so `1 + hi` grows by 4).
3. Refine inside the bracket in `x = ln(1+z)`: a secant step of the Illinois type (the weights of the end that stays are halved) when it is inside the bracket, a bisection every fourth step and when the secant is outside. Stop when `f(z) = target`, when `hi - lo <= 2 eps hi`, or when the new point is not inside the bracket; the end with the smaller residual is returned. After 200 steps: `NoConvergence`.
4. An error of `f` passes through.
The Illinois rule is named here as a method; no paper about it was read and no accuracy claim depends on one.
The contract needs `f` to rise; a closed model whose luminosity distance does not rise up to the answer is outside it.

## redshift_at_comoving_distance
Definition: `z` with `comoving_distance(c, z) = value` (see `docs/methods/distance.md`). `value` finite and at least 0.

## redshift_at_luminosity_distance
Definition: `z` with `luminosity_distance(c, z) = value`. `value` finite and at least 0.

## redshift_at_distance_modulus
Definition: the distance modulus is `mu = 5 log10(D_L / Mpc) + 25`. The code computes `D_L = 10^((mu - 25) / 5)` and calls the luminosity distance solver. `value` must be finite; a `D_L` that is not finite gives `NoValue`.
