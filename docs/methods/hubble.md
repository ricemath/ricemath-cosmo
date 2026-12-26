# Methods: hubble

Starting equations (stated here, not copied from a paper): the Friedmann equation of a Friedmann-Lemaitre-Robertson-Walker model,
`H^2 = (8 pi G / 3) rho - k c^2 / a^2`, with `a = 1 / (1 + z)`; matter `rho ~ a^-3`, radiation `rho ~ a^-4`, and dark energy with the continuity equation `d rho / d ln a = -3 (1 + w) rho`. Divide by `H0^2` and use `Omega_i = (8 pi G / 3 H0^2) rho_i(0)` and `Omega_k = -k c^2 / (a0 H0)^2`. Then

`E(z)^2 = or0 (1+z)^4 + om0 (1+z)^3 + ok0 (1+z)^2 + ode0 f(z)`, with `f(z) = rho_de(z) / rho_de(0)`.

## e_function
Calculates: `E(z) = H(z) / H0`, no unit.
Derivation: the equation above, from the starting equations of this file.
Steps of the code: check `z` finite and at least 0 (`InvalidInput` name `z`). With `y = 1 + z` and `a = 1 / y` compute `P(a) = a^4 E^2 = or0 + a (om0 + a ok0) + ode0 d(a)` (`Cosmology::scaled_e2`; `d(a) = a^4 f`). If `P` is not above 0, `NoValue`. The result is `y * y * sqrt(P)`; a result that is not finite gives `NoValue`. The bounded form avoids an overflow of `(1+z)^4` before the result itself overflows. When `ode0 = 0` the dark energy term is skipped.
Range: `z >= 0`, validated to `1e10` (`f64`) and `1e9` (`f32`).

## inv_e_function
Calculates: `1 / E(z)`.
Steps: the same `y`, `a`, `P` as `e_function`, the same checks; the result is `1 / (y * y * sqrt(P))` as `(1/y^2) / sqrt(P)`, so a large `E` gives a small value and underflow is not an error. A non-finite value gives `NoValue`.
Derivation: reciprocal of `e_function`.

## hubble_parameter
Calculates: `H(z) = H0 E(z)` in km/s/Mpc (the unit of `h0`).
Steps: the checks and `P` of `e_function`; the result is `h0 * (y * y * sqrt(P))`; a non-finite value gives `NoValue`.
Source: a definition (`H0` times `E`).
