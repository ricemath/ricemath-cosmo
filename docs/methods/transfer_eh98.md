# Methods: transfer_eh98

Fitting formulas of Eisenstein and Hu (1998) for the dimensionless linear matter transfer function `T(k)` (`T(0) = 1`), with and without baryonic acoustic oscillations. Units: wave number `k` in h/Mpc (converted internally to `kk = k * h` in 1/Mpc where the paper uses 1/Mpc), dimensionless `omega_m`, `omega_b`, and `h = H0 / (100 km/s/Mpc)`, and `t_cmb` in K (`theta = t_cmb / 2.7`, `wm = omega_m h^2`, `wb = omega_b h^2`, `fb = omega_b / omega_m`, `fc = 1 - fb`).

## transfer_eh98
Calculates: the baryonic transfer function `T(k) = fb * T_b(k) + fc * T_c(k)` (Eq. 16 of Eisenstein and Hu 1998).
Steps: check `k >= 0`, `omega_m > 0`, `0 < omega_b <= omega_m`, `h > 0`, `t_cmb > 0` (all finite). Evaluate equality redshift and scale `z_eq`, `k_eq` (Eqs. 2, 3), drag redshift `z_d` (Eq. 4), baryon-to-photon ratios `R(z_d)`, `R(z_eq)` and sound horizon `s` (Eqs. 5, 6), Silk damping scale `k_silk` (Eq. 7), dimensionless wave number `q = kk / (13.41 k_eq)` (Eq. 10), CDM parameters `alpha_c`, `beta_c` (Eqs. 11, 12), and `T_c` from `t0_tilde` (Eqs. 17-20). Evaluate baryon amplitude `alpha_b` via `y = (1 + z_eq) / (1 + z_d)` and `G(y)` (Eqs. 14, 15), node shift `beta_node`, `s_tilde`, `beta_b` (Eqs. 22-24), spherical Bessel factor `j_0(kk s_tilde)` (replaced by `1` for `x < 1e-8`), Silk exponential, and `T_b` (Eq. 21). Return `fb * T_b + fc * T_c` checked finite.
Range and errors: `InvalidInput` naming the failing argument; `NoValue` for a non-finite result. The source calibrates `0.025 < omega_m h^2 < 0.25` and `0 <= omega_b / omega_m <= 1` assuming three massless neutrino species and standard recombination; other positive values are evaluated without a range error.
Source: every equation and numerical coefficient is published in Eisenstein and Hu (1998), Section 2, Eqs. (2)-(7), (10)-(12), (14)-(24), and calibrated range in Section 3.3 (read directly).

## transfer_eh98_nowiggle
Calculates: the smooth (zero-oscillation) transfer function `T_0(k) = L_0 / (L_0 + C_0 q^2)` using the effective shape parameter `Gamma_eff`.
Steps: check `k >= 0`, `omega_m > 0`, `0 <= omega_b <= omega_m`, `h > 0`, `t_cmb > 0` (all finite). Compute the approximate sound horizon `s` (Eq. 26), suppression factor `alpha_Gamma` (Eq. 31), effective shape `Gamma_eff` (Eq. 30, using `ks = k * h * s`), scaled wave number `q = k theta^2 / Gamma_eff` (Eq. 28), `L_0 = ln(2 e + 1.8 q)`, and `C_0 = 14.2 + 731 / (1 + 62.5 q)` (Eq. 29). Return `L_0 / (L_0 + C_0 q^2)` checked finite.
Range and errors: `InvalidInput` naming the failing argument (`omega_b = 0` is allowed and reduces to the zero-baryon form); `NoValue` for a non-finite result. The source calibrates the smooth fit for `omega_b / omega_m` below about `0.5`.
Source: every equation and numerical coefficient is published in Eisenstein and Hu (1998), Section 2, Eqs. (26), (28)-(31), and Section 3.3 (read directly).
