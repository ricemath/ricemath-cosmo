# Methods: distance

Starting equations: the metric `ds^2 = -c^2 dt^2 + a(t)^2 [d chi^2 + S_k(chi)^2 d Omega^2]` and the null path of light `c dt = -a d chi`. With `a = 1/(1+z)`, `dz = -(1+z)^2 da` ... the comoving distance is `D_C = c integral dz / H(z) = D_H chi`, `D_H = c / H0` and `chi = integral from 0 to z of dz' / E(z')`. The transverse comoving distance is `D_M = D_H chi S(ok0 chi^2)`, with `S(u) = sinh(sqrt(u)) / sqrt(u)` for `u > 0`, 1 for `u = 0`, `sin(sqrt(-u)) / sqrt(-u)` for `u < 0` (the sphere, the plane and the hyperbolic space). The definition of the luminosity distance is `F = L / (4 pi D_L^2)`; with the energy loss factor `(1+z)^2` it gives `D_L = (1+z) D_M`. The angular diameter distance is `D_A = D_M / (1+z)`. `c = 299792.458 km/s` is the exact value of the SI definition.

## comoving_distance
Calculates: `D_C(z)` in Mpc. Steps: check `z`; integrate the integrand `a / sqrt(P(a))`, `a = exp(-x)`, over `x` from 0 to `ln_1p(z)` with the crate integration rule (the variable `x = ln(1+z)` keeps the integrand smooth, and `ln_1p` keeps relative accuracy at small `z`); a `P <= 0` gives NaN and then an error; multiply by `D_H`. Result must be finite.

## luminosity_distance
Calculates: `D_L = (1+z) D_H chi S(ok0 chi^2)`. The curvature factor for `u < 0` fails with `NoValue` when `sqrt(-u)` is at or above pi (at or beyond the antipode of the closed model). Range as `comoving_distance`.

## angular_diameter_distance
Calculates: `D_A = D_H chi S(ok0 chi^2) / (1+z)`. Same checks as `luminosity_distance`.

## luminosity_erg_s
Calculates: `L = 4 pi D_L^2 F`, the luminosity in erg/s from the flux `F` in erg/s/cm^2. Steps: `F` must be finite and at least 0; `D_L` in cm is `luminosity_distance` times the cm per Mpc (the parsec is `648000 / pi` astronomical units; the astronomical unit is exactly 149597870700 m); the product is checked finite. Definition of the luminosity distance.

## flux_erg_s_cm2
Calculates: `F = L / (4 pi D_L^2)`, the inverse of `luminosity_erg_s`. `L` at least 0, `D_L` as above.

## band_luminosity_erg_s
Calculates: the luminosity in the rest-frame band that is the observed band shifted by `1 + z`, from a power-law photon spectrum with photon index `Gamma`.
Derivation: with the photon flux per energy `N(E) ~ E^-Gamma`, the energy flux in a band `[E1, E2]` is `integral E N dE ~ E2^(2-Gamma) - E1^(2-Gamma)`. The rest band `[(1+z) E1, (1+z) E2]` scales this by `(1+z)^(2-Gamma)`. So the rest-band flux is `F (1+z)^(Gamma-2)`, and the luminosity is `4 pi D_L^2` times it. With `Gamma = 2` the result is `luminosity_erg_s`. Steps: `Gamma` finite; `luminosity_erg_s`; multiply by `powf(1+z, Gamma - 2)`; result finite.
