# Methods: volume

Starting equations are those of `docs/methods/distance.md` and `docs/methods/transverse.md`. In the FLRW metric `ds^2 = -c^2 dt^2 + a^2 [d chi^2 + S_k(chi)^2 d Omega^2]`, the comoving volume element is `dV = D_H^3 (x S(ok0 x^2))^2 dx dOmega = D_M^2 dD_C dOmega` where `x = chi(z)` and `dD_C = D_H dx = D_H dz / E(z)`. All volumes are in `Mpc^3` (or `Mpc^3 / sr` per unit redshift for the differential volume).

## comoving_volume
Calculates: the whole-sky comoving volume out to redshift `z`, `V(z) = (4 pi / 3) D_C^3 g(4 ok0 chi^2)`, in `Mpc^3`.
Derivation: integrating `dV` over the whole sky (`4 pi` sr) and `x` from `0` to `chi` gives `V = 4 pi D_H^3 integral_0^chi (x S(ok0 x^2))^2 dx`. For `ok0 > 0`, let `a = sqrt(ok0)`: `x S(ok0 x^2) = sinh(a x) / a`, and using `sinh^2(a x) = (cosh(2 a x) - 1) / 2` gives `integral_0^chi sinh^2(a x) / a^2 dx = (sinh(2 a chi) / (2 a) - chi) / (2 a^2) = (chi^3 / 3) * 6 (sinh(t) / t - 1) / v` with `v = 4 ok0 chi^2` and `t = sqrt(v) = 2 a chi`. For `ok0 < 0`, replacing `sinh` by `sin` and `t = sqrt(-v)` gives `g(v) = 6 (sin(t) / t - 1) / v`, valid for `t < 2 pi` (before the antipode). Expanding `sinh(t) / t - 1 = sum_{n >= 0} t^{2n+2} / (2n + 3)!` gives the cancellation-free power series `g(v) = 6 sum_{n >= 0} v^n / (2n + 3)! = 1 + v / 20 + v^2 / 840 + ...` with `term_{n+1} = term_n * v / ((2n + 4)(2n + 5))`.
Steps: check `z` (finite, at least 0); compute `x = chi(c, z)` and `v = 4 * ok0 * x^2`; evaluate `g = volume_factor(v)` using the series for `|v| <= 4` (up to 40 terms, stopping when `|term| <= 0.25 * EPSILON * |sum|`), `6 (sinh(t) / t - 1) / v` for `v > 4`, and `6 (sin(t) / t - 1) / v` for `v < -4` (`NoValue` when `t >= 2 pi`); return `(4 pi / 3) (D_H x)^3 g` checked finite.
Range and errors: `InvalidInput` naming `z`; `NoValue` if `P <= 0`, at or beyond the closed-model antipode, or non-finite; `NoConvergence` at an integration limit.

## comoving_volume_between
Calculates: the whole-sky comoving volume in the redshift shell `[z1, z2]` (`z2 >= z1`), in `Mpc^3`, integrated directly without subtracting enclosed volumes.
Derivation: integrating `4 pi D_H^3 (x S(ok0 x^2))^2 dx` from `x1 = chi(z1)` to `x1 + dx`, where `dx = D_C12 / D_H`.
Steps: check `z1 >= 0`, `z2 >= 0` (finite), and `z2 >= z1`; compute `x1 = chi(c, z1)` and `dx = comoving_distance_between(c, z1, z2) / d_h`; return `NoValue` if `ok0 < 0` and `sqrt(-ok0) * (x1 + dx) >= pi`; integrate `(x S(ok0 x^2))^2` from `x1` to `x1 + dx` with the crate integration rule; multiply by `4 pi D_H^3` and check finite.
Range and errors: `InvalidInput` naming `z1` or `z2`; `NoValue` at or beyond the closed-model antipode, `P <= 0`, or non-finite; `NoConvergence` at an integration limit.

## survey_comoving_volume
Calculates: the comoving volume in a redshift shell `[z1, z2]` over a sky patch of area `area_deg2` square degrees, in `Mpc^3`: `comoving_volume_between(c, z1, z2) * (area_deg2 / sky)`, where `sky = 4 pi (180 / pi)^2` square degrees is the whole sky.
Steps: compute `sky`; check `area_deg2 > 0 && area_deg2 <= sky` (`InvalidInput` naming `area_deg2` otherwise, also rejecting `NaN`); compute `shell = comoving_volume_between(c, z1, z2)`; return `shell * (area_deg2 / sky)` checked finite.
Range and errors: `InvalidInput` naming `area_deg2`, `z1`, or `z2`; inherits `NoValue` and `NoConvergence` from `comoving_volume_between`.
Source: definition of sky fraction `area_deg2 / (4 pi (180 / pi)^2)`.

## differential_comoving_volume
Calculates: the differential comoving volume `dV / (dz dOmega) = D_H D_M(z)^2 / E(z)`, in `Mpc^3` per unit redshift per steradian.
Derivation: directly from `dV = D_M^2 dD_C dOmega` and `dD_C / dz = D_H / E(z)`.
Steps: check `z` (finite, at least 0); evaluate `p = c.scaled_e2(1 / (1 + z))` (`NoValue` if `p <= 0`); compute `m = D_H * transverse_ratio(c, z)`; return `D_H * m * m * (1 / ((1 + z)^2 * sqrt(p)))` checked finite.
Range and errors: `InvalidInput` naming `z`; `NoValue` if `P <= 0`, at or beyond the closed-model antipode, or non-finite; `NoConvergence` at an integration limit.
