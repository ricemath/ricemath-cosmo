# Methods: transverse

Starting equations are those of `docs/methods/distance.md` and `docs/methods/hubble.md`: the FLRW metric `ds^2 = -c^2 dt^2 + a(t)^2 [d chi^2 + S_k(chi)^2 d Omega^2]`, `D_H = c / H0`, `chi(z1, z2) = integral_{z1}^{z2} dz / E(z)`, and curvature factor `S(u) = sinh(sqrt(u)) / sqrt(u)` for `u > 0`, `1` for `u = 0`, `sin(sqrt(-u)) / sqrt(-u)` for `u < 0` (with `NoValue` when `u < 0` and `sqrt(-u) >= pi`, at or beyond the antipode of a closed model). All distances are in Mpc.

## hubble_distance
Calculates: the Hubble distance `D_H = c / H0` in Mpc (`SPEED_OF_LIGHT_KM_S / c.h0()`, where `c = 299792.458 km/s` is the exact SI value).
Steps: returns `c.hubble_distance_mpc()`. No error return (a checked `Cosmology` has finite `h0 > 0`).
Source: definition of the Hubble distance `c / H0`.

## transverse_comoving_distance
Calculates: `D_M(z) = D_H chi(0, z) S(ok0 chi(0, z)^2)` in Mpc.
Derivation: from the FLRW metric, an object of comoving transverse size `l` at radial coordinate `chi` subtends angle `l / (D_H chi S(ok0 chi^2))`.
Steps: check `z` (finite, at least 0); multiply `c.hubble_distance_mpc()` by `transverse_ratio(c, z)` (which integrates `comoving_integrand` over `x = ln(1 + z)` from `0` to `ln_1p(z)` and applies `curvature_factor`) and check finite.
Range and errors: `InvalidInput` naming `z`; `NoValue` if `P(a) <= 0`, at or beyond the closed-model antipode, or non-finite result; `NoConvergence` at an integration limit.

## comoving_distance_between
Calculates: the line-of-sight comoving distance between two redshifts `z1 <= z2`, `D_C12 = D_H chi(z1, z2)`, in Mpc.
Derivation: integrating the null geodesic `c dt = -a d chi` between `z1` and `z2` in `x = ln(1 + z)` gives `chi12 = integral_{ln(1+z1)}^{ln(1+z2)} a / sqrt(P(a)) dx`.
Steps: check `z1 >= 0`, `z2 >= 0` (finite), and `z2 >= z1`; integrate `comoving_integrand` directly from `z1.ln_1p()` to `z2.ln_1p()` (one integral, preserving relative accuracy for near redshifts; `z1 == z2` gives `0`); multiply by `c.hubble_distance_mpc()` and check finite.
Range and errors: `InvalidInput` naming `z1` or `z2`; `NoValue` or `NoConvergence` as in `comoving_distance`.

## angular_diameter_distance_between
Calculates: the angular diameter distance from an observer at `z1` to a source at `z2 >= z1`, `D_A12 = D_H chi12 S(ok0 chi12^2) / (1 + z2)`, in Mpc.
Derivation: by homogeneity of the FLRW spatial slices, placing the observer at `z1` gives comoving radial separation `chi12` and transverse comoving distance `D_H chi12 S(ok0 chi12^2)`; multiplying by the scale factor `a(z2) = 1 / (1 + z2)` converts to proper transverse distance at emission.
Steps: compute `chi12 = chi_between(c, z1, z2)`; multiply `c.hubble_distance_mpc() * chi12 * curvature_factor(c.ok0() * chi12 * chi12) / (1 + z2)` and check finite.
Range and errors: `InvalidInput` naming `z1` or `z2`; `NoValue` if `P <= 0`, at or beyond the closed-model antipode for `chi12`, or non-finite; `NoConvergence` at an integration limit.

## particle_horizon
Calculates: the comoving particle horizon at redshift `z`, `D_PH(z) = D_H integral_z^infty dz' / E(z')`, in Mpc.
Derivation: light travelling from `t = 0` (`a = 0`) to `t(z)` (`a = 1 / (1 + z)`) covers comoving distance `c integral_0^{t(z)} dt' / a(t') = D_H integral_0^{1/(1+z)} da / (a^2 E(a)) = D_H integral_0^{1/(1+z)} da / sqrt(P(a))`. Substituting `s = sqrt(a)` (`da = 2 s ds`) gives `D_PH(z) = D_H integral_0^{(1+z)^{-1/2}} 2 s / sqrt(P(s^2)) ds`.
Steps: check `z` (finite, at least 0); compute `early_w` (`-1` for Lambda, `w` for `ConstantW`, `w0 + wa` for `W0Wa`); if `or0 == 0 && om0 == 0 && (ode0 == 0 || 1 - 3 * early_w >= 2)`, return `NoValue` (integral diverges at `s = 0`); otherwise integrate `2 s / sqrt(P(s^2))` from `0` to `1 / sqrt(1 + z)`, multiply by `c.hubble_distance_mpc()`, and check finite.
Range and errors: `InvalidInput` naming `z`; `NoValue` if the integral diverges, `P <= 0`, or non-finite; `NoConvergence` at an integration limit.

## sound_horizon
Calculates: the comoving photon-baryon sound horizon at redshift `z`, `r_s(z) = integral_0^{t(z)} c_s(t') dt' / a(t')`, in Mpc.
Derivation: in the tightly coupled photon-baryon fluid, radiation provides the pressure `p = rho_gamma c^2 / 3` and enthalpy density `rho + p / c^2 = rho_b + (4/3) rho_gamma`, so the adiabatic sound speed is `c_s = c / sqrt(3 (1 + R))` with `R = (3 rho_b) / (4 rho_gamma) = (3 ob0 a) / (4 ogamma0) = r0 a`. Substituting `dt' / a' = (D_H / c) da / sqrt(P(a))` and `s = sqrt(a)` yields `r_s(z) = D_H integral_0^{(1+z)^{-1/2}} 2 s / (sqrt(P(s^2)) sqrt(3 (1 + r0 s^2))) ds`.
Steps: check `ob0` finite in `[0, c.om0()]`, then `z` finite and at least 0; return `NoValue` if `c.ogamma0() == 0`; set `r0 = 3 * ob0 / (4 * c.ogamma0())`; integrate `2 s / (sqrt(P(s^2)) sqrt(3 (1 + r0 s^2)))` from `0` to `1 / sqrt(1 + z)`; multiply by `c.hubble_distance_mpc()` and check finite.
Range and errors: `InvalidInput` naming `ob0` then `z`; `NoValue` when there are no photons, `P <= 0`, or non-finite result; `NoConvergence` at an integration limit.
