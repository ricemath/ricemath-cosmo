# Methods: time

Starting equations: from the FLRW scale factor `a(t) = 1 / (1 + z)` and the Hubble parameter `H(z) = (da/dt) / a = H0 E(z)`, differentiating `a = (1 + z)^{-1}` gives `da = -dz / (1 + z)^2`, so `dt = da / (a H) = -dz / ((1 + z) H(z)) = -t_H dz / ((1 + z) E(z))` with `t_H = 1 / H0`. With `P(a) = a^4 E(z)^2` (see `docs/methods/hubble.md`), `E(z) = a^{-2} sqrt(P(a))`. All times are in Gyr (`10^9` Julian years of `365.25 * 86400` s).

## hubble_time
Calculates: the Hubble time `t_H = 1 / H0` in Gyr: `HUBBLE_TIME_GYR_KM_S_MPC / c.h0()`, where `HUBBLE_TIME_GYR_KM_S_MPC = (MEGAPARSEC_M / 1000) / GIGAYEAR_S` (derived from the exact au, parsec `648000 / pi` au, and Julian year definitions).
Steps: convert `HUBBLE_TIME_GYR_KM_S_MPC` to `T` and divide by `c.h0()`. No error return (a checked `Cosmology` has finite `h0 > 0`).
Source: definition of the Hubble time `1 / H0` in Gyr.

## lookback_time
Calculates: the elapsed time from redshift `z` to today, `t_L(z) = t_H integral_0^z dz' / ((1 + z') E(z'))`, in Gyr.
Derivation: substituting `x = ln(1 + z')` (`a = exp(-x)`, `dx = dz' / (1 + z')`) and `E = a^{-2} sqrt(P(a))` gives `t_L(z) = t_H integral_0^{ln(1+z)} a^2 / sqrt(P(a)) dx`.
Steps: check `z` (finite, at least 0); integrate `a^2 / sqrt(P(a))` (returning `NaN` when `P(a) <= 0`) over `x` from `0` to `z.ln_1p()` with the crate integration rule; multiply by `hubble_time(c)` and check finite.
Range and errors: `InvalidInput` naming `z`; `NoValue` if `P(a) <= 0` on the interval or the result is not finite; `NoConvergence` at an integration limit.

## lookback_time_between
Calculates: the time elapsed between redshift `z2` and redshift `z1` (`z2 >= z1`), `t_H integral_{z1}^{z2} dz' / ((1 + z') E(z'))`, in Gyr.
Derivation: same substitution `x = ln(1 + z')` as `lookback_time`, integrated directly from `ln(1 + z1)` to `ln(1 + z2)` to avoid subtracting two lookback times.
Steps: check `z1 >= 0`, `z2 >= 0` (finite), and `z2 >= z1`; return `0` immediately when `z1 == z2`; otherwise integrate `a^2 / sqrt(P(a))` from `z1.ln_1p()` to `z2.ln_1p()`, multiply by `hubble_time(c)`, and check finite.
Range and errors: `InvalidInput` naming `z1` or `z2`; `NoValue` or `NoConvergence` as in `lookback_time`.

## age
Calculates: the age of the universe at redshift `z`, `t(z) = t_H integral_z^infty dz' / ((1 + z') E(z'))`, in Gyr.
Derivation: in terms of `a = 1 / (1 + z')`, `dz' / ((1 + z') E) = da / (a E) = a / sqrt(P(a)) da`. Substituting `s = sqrt(a)` (`a = s^2`, `da = 2 s ds`) gives `t(z) = t_H integral_0^{(1+z)^{-1/2}} 2 s^3 / sqrt(P(s^2)) ds`. Near `s = 0`, `P(s^2)` approaches `or0 + om0 s^2`, so the integrand is smooth at `s = 0` whenever matter or radiation is present.
Steps: check `z` (finite, at least 0); determine `early_w` (`-1` for Lambda, `w` for `ConstantW`, `w0 + wa` for `W0Wa`); if `or0 == 0 && om0 == 0 && ok0 <= 0 && (ode0 == 0 || early_w <= -1)`, return `NoValue` (the integral to `a = 0` diverges); otherwise integrate `2 s^3 / sqrt(P(s^2))` (returning `NaN` when `P <= 0`) from `0` to `1 / sqrt(1 + z)`, multiply by `hubble_time(c)`, and check finite.
Range and errors: `InvalidInput` naming `z`; `NoValue` when the integral diverges, `P <= 0` on the interval, or the result is not finite; `NoConvergence` at an integration limit.
