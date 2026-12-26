# Methods: recombination

Empirical fitting formulas for the dimensionless last-scattering redshift `z_*` and baryon-drag redshift `z_d` as functions of the dimensionless physical densities `wb = Omega_b h^2` and `wm = Omega_m h^2` (where `h = H0 / (100 km/s/Mpc)` and baryons are included in total matter). Both fits assume the standard recombination history of their sources (CMB temperature 2.726 K, neutrino radiation fraction 0.405, helium mass fraction about 0.23 in Hu and Sugiyama 1996, Appendix E).

## recombination_redshift_hs96
Calculates: the dimensionless last-scattering redshift `z_* = 1048 (1 + 0.00124 wb^{-0.738}) (1 + g1 wm^{g2})`, with `g1 = 0.0783 wb^{-0.238} / (1 + 39.5 wb^{0.763})` and `g2 = 0.560 / (1 + 21.1 wb^{1.81})`.
Steps: check `baryon_h2` finite in `[0.0025, 0.25]`, `matter_h2` finite in `[0.025, 0.64]`, and `baryon_h2 <= matter_h2` (bounds converted to `T`); evaluate `g1`, `g2`, and `z_*` via `Float::powf`; return the result checked finite.
Range and errors: `InvalidInput` naming `baryon_h2` or `matter_h2` if non-finite, outside the inclusive range, or `baryon_h2 > matter_h2`; `NoValue` if the result is not finite.
Source: the formula and all coefficients are published in Hu and Sugiyama (1996), Appendix E, Eq. (E-1) (read directly), together with the density range in the Appendix E introduction.

## drag_redshift_eh98
Calculates: the dimensionless baryon-drag redshift `z_d = 1291 wm^{0.251} / (1 + 0.659 wm^{0.828}) * (1 + b1 wb^{b2})`, with `b1 = 0.313 wm^{-0.419} (1 + 0.607 wm^{0.674})` and `b2 = 0.238 wm^{0.223}`.
Steps: check `baryon_h2` finite in `[0.0025, 0.25]`, `matter_h2` finite in `[0.025, 0.25]`, and `baryon_h2 <= matter_h2` (bounds converted to `T`); evaluate `b1`, `b2`, and `z_d` via `Float::powf`; return the result checked finite.
Range and errors: `InvalidInput` naming `baryon_h2` or `matter_h2` if non-finite, outside the inclusive range, or `baryon_h2 > matter_h2`; `NoValue` if the result is not finite.
Source: the formula and all coefficients are published in Eisenstein and Hu (1998), Eq. (4) (read directly). The upper matter bound `0.25` intersects the Hu and Sugiyama (1996) Appendix E range with the transfer-function calibration range of Eisenstein and Hu (1998), Section 3.3 (read directly).
