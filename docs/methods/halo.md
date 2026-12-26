# Methods: halo

Masses are in solar masses, lengths are proper kpc. An overdensity `Delta` is relative to the critical density `rho_c(z) = 3 H(z)^2 / (8 pi G)`. An NFW halo has the mass `M` inside the radius `R` and the concentration `C = R / r_s`. With `m(x) = ln(1+x) - x/(1+x)` the NFW density is `rho(r) = rho_s / (y (1+y)^2)`, `y = r / r_s`, and the mass inside `r` is `4 pi rho_s r_s^3 m(y)`. So `rho_s = M / (4 pi r_s^3 m(C))`.
The function `nfw_m(x)` of the code is `m(x)`: for `x < 0.1` the series `sum over k >= 2 of (-1)^k (k-1)/k x^k` (the terms k = 2 to 29; the series is the expansion of `ln(1+x) - x/(1+x)` because `ln(1+x) = sum (-1)^(k+1) x^k / k` and `x/(1+x) = sum (-1)^(k+1) x^k`), otherwise `ln_1p(x) - x/(1+x)`; the series avoids the loss of digits by subtraction at small `x`.
All lengths, masses and `r` must be finite and above 0 (`r` at least 0 where stated); results must be finite, else `NoValue`.

## virial_overdensity_bn98
Calculates: the virial overdensity relative to the critical density, `Delta_c = 18 pi^2 + 82 x - 39 x^2`, `x = Omega_m(z) - 1`.
Source: Bryan and Norman (1998), Eq. 6 (read directly); the paper gives the fit for a flat model with a cosmological constant, accurate to 1 percent for `Omega(z)` from 0.1 to 1 (as the doc comment of the function says). The code gives `NoValue` for another model.

## halo_radius_kpc
Calculates: `R` for mass `M` and overdensity `Delta`: `M = (4 pi / 3) R^3 Delta rho_c` with `rho_c = 3 H^2 / (8 pi G)` gives `R^3 = 2 G M / (Delta H^2)`. Steps: `H = hubble_parameter(c, z)`; `cube = RADIUS_CONSTANT * M / (Delta H^2)`; cube root. `RADIUS_CONSTANT` is `2000 G M_sun / Mpc` and converts the units to kpc.
Gap: `G M_sun` is the nominal value of IAU 2015 Resolution B3; it was not read.

## halo_mass_msun
Calculates: `M = R^3 Delta H^2 / RADIUS_CONSTANT`, the inverse of `halo_radius_kpc`. Same gap.

## nfw_density_msun_kpc3
Calculates: `rho(r) = M / (4 pi r_s^3 m(C)) / (y (1+y)^2)`, `r_s = R / C`.
Source: Navarro, Frenk and White (1997), Eqs. 1 and 2 (read directly), written with the mass `M` inside `R` instead of `rho_s`.

## nfw_enclosed_mass_msun
Calculates: `M(<r) = M m(y) / m(C)`, `y = r C / R`; 0 for `r = 0`. Derivation: the integral of `4 pi r^2 rho dr` of the NFW density gives `4 pi rho_s r_s^3 m(y)`.

## nfw_circular_velocity_km_s
Calculates: `v = sqrt(G M(<r) / r)` (balance of gravity and the centripetal acceleration for a circular orbit); 0 for `r = 0`. Uses `G M_sun / kpc` in km^2 s^-2 (same gap as `halo_radius_kpc`).

## nfw_potential_km2_s2
Calculates: `Phi(r) = -(G M / (r_s m(C))) ln(1+y) / y`, and `-(G M / (r_s m(C)))` at `r = 0`. Derivation: solve the Poisson equation `(1/r^2) d/dr (r^2 dPhi/dr) = 4 pi G rho` with the enclosed mass above and `Phi -> 0` at infinity. Same gap.

## nfw_convert_concentration
Calculates: the concentration for another overdensity of the same halo. The mean density inside `R_Delta` is `Delta rho_c = 3 rho_s m(c) / c^3`, so `g(c) = m(c) / c^3` is proportional to `Delta`. The code looks for `x` with `g(x) = g(C) Delta_to / Delta_from`.
Steps: `g` falls for all `x`. Bracket: double `x` while `g(hi) > target`, or halve `x` while `g(lo) < target`, at most 200 times (then `NoConvergence`). Then 200 bisection steps. The result is the middle of the bracket. A target that is not finite and above 0 gives `NoValue`.
