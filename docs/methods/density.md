# Methods: density

Starting equations are those of `docs/methods/hubble.md`. With `a = 1 / (1+z)`, `P(a) = a^4 E^2` and `y = 1 + z`, the density parameter of a species is `Omega_i(z) = (8 pi G / 3 H(z)^2) rho_i(z)`.
For matter `rho ~ a^-3`: `Omega_m(z) = om0 a^-3 / E^2 = om0 a / P`. For radiation `rho ~ a^-4`: `Omega_r(z) = or0 a^-4 / E^2 = or0 / P`. For curvature, `Omega_k(z) = ok0 a^-2 / E^2 = ok0 a^2 / P`. For dark energy `Omega_de(z) = ode0 f / E^2 = ode0 d(a) / P` with `d(a) = a^4 f`.
Every function checks `z` (finite, at least 0) and `P > 0` (`NoValue` otherwise), then returns a value that must be finite.

## omega_matter
Calculates: `Omega_m(z) = om0 a / P`. Derivation above. Unit: none.

## omega_dark_energy
Calculates: `Omega_de(z) = ode0 d(a) / P`; the result is exactly 0 when `ode0 = 0` (the term is not evaluated). `d(a)` is `1/a^-4 = a^4` for Lambda, `a^(1 - 3w)` for constant `w` and `a^(1 - 3 (w0 + wa)) exp(-3 wa (1 - a))` for `(w0, wa)`.

## omega_photon
Calculates: `Omega_gamma(z) = ogamma0 / P`, with `ogamma0` the value stored in the model.

## omega_neutrino
Calculates: `Omega_nu(z) = onu0 / P`, with `onu0` the value stored in the model. The neutrinos are treated as massless, like radiation.

## omega_curvature
Calculates: `Omega_k(z) = ok0 a^2 / P`.

## critical_density
Calculates: `rho_c(z) = 3 H(z)^2 / (8 pi G)` in kg/m^3.
Steps: `E = y * y * sqrt(P)` as in `e_function`; the result is `(K h0 E) (h0 E)` with `K = 3 (1000 / Mpc)^2 / (8 pi G)` (a crate constant) and `h0` in km/s/Mpc.
Gap: the value of `G` (CODATA 2018 value in `constants.rs`) was not read, so the function is not complete.

## dark_energy_density_scale
Calculates: `f(z) = rho_de(z) / rho_de(0)`.
Derivation: the continuity equation gives `ln f = 3 integral from a to 1 of (1 + w(a')) da' / a'`. Lambda (`w = -1`): `f = 1`. Constant `w`: `f = y^(3 (1 + w))`. The two-parameter form `w(a) = w0 + wa (1 - a)` (the form of Chevallier and Polarski, and of Linder, which were not read; here it is a definition): the integral is `3 (1 + w0 + wa) ln(1/a) - 3 wa (1 - a)`, so `f = y^(3 (1 + w0 + wa)) exp(-3 wa z / y)`, because `1 - a = z / y`. The code uses `powf` and `exp` of these arguments. Check: `z` finite, at least 0.

## dark_energy_w
Calculates: `w(z)`: -1 for Lambda, `w` for constant `w`, and `w0 + wa z / (1 + z)` for the two-parameter form (`1 - a = z / (1 + z)`). Definition of the model type.

## growth_factor
Calculates: the linear growth factor `D(z) / D(0)` for Lambda, no radiation and positive `om0`.
Steps: any other model gives `InvalidInput` (name `c`). `D(a) / D(1) = [E(a) I(a) / a^2... ]` in the code: `sqrt(P) I(a) / a^2` divided by the same at `a = 1`, with `I(a) = integral from 0 to sqrt(a) of 2 s^7 / P(s^2)^(3/2) ds` evaluated with the crate integration rule. `z = 0` returns exactly 1.
Gap: this is the integral form that the spec attributes to Heath (1977). The paper was not read and the form is not derived here, so the function is not complete.

## growth_rate
Calculates: `f = d ln D / d ln a`. Steps: `a dP/da / (2 P) - 2 + a^4 / (P^(3/2) I(a))` with `dP/da = om0 + 2 ok0 a + 4 ode0 a^3`. Same gap as `growth_factor`.
