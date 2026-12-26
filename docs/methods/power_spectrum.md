# Methods: power_spectrum

Linear matter power spectrum and its top-hat variance normalisation `sigma8`. Units: wave number `k` in h/Mpc, spectrum `P(k, z)` in `(Mpc/h)^3`, amplitude `A` in `(Mpc/h)^(3 + n_s)`, dimensionless `omega_b`, `n_s`, `sigma8`, and CMB temperature `t_cmb` in K. The dimensionless Hubble parameter is `h = c.h0() / 100`.

## power_spectrum_eh98
Calculates: the linear matter power spectrum `P(k, z) = A k^{n_s} T(k)^2 D(z)^2` in `(Mpc/h)^3`, where `T` is `transfer_eh98` and `D` is `growth_factor` (normalised to `D(0) = 1`).
Steps: check `z` (finite, at least 0), `n_s` finite, `amplitude` finite and at least 0; evaluate `t = transfer_eh98(k, c.om0(), omega_b, h, t_cmb)` and `d = growth_factor(c, z)`; compute `k^{n_s}` with `k = 0` returning `0` when `n_s > 0` and `NoValue` otherwise; return `amplitude * kn * t * t * d * d` checked finite.
Range and errors: `InvalidInput` for `k`, `z`, `n_s`, `amplitude`, `omega_b`, `t_cmb`, or a model rejected by `growth_factor`; `NoValue` for `k = 0` with `n_s <= 0` or a non-finite result; `NoConvergence` from `growth_factor`.
Source: the form `P(k) = A k^{n_s} T(k)^2` is published in Eisenstein and Hu (1998), Section 2 (text after Eq. 1, read directly), with transfer coefficients from `docs/methods/transfer_eh98.md`. The growth factor `D(z)` comes from `docs/methods/density.md#growth_factor` (which cites Heath 1977 with `read: none`).

## sigma8_from_amplitude
Calculates: `sigma8`, the root mean square of the linear density contrast smoothed by a spherical top-hat of radius `R = 8 Mpc/h` at `z = 0`.
Derivation: the Fourier transform of the normalised spherical top-hat of radius `R` is `W(k R) = (3 / (4 pi R^3)) integral_{|r| <= R} exp(-i k . r) d^3 r`. Integrating over the polar angle gives `(3 / (k R^3)) integral_0^R r sin(k r) dr = 3 (sin x - x cos x) / x^3` with `x = k R`. For small `x`, expanding `sin x - x cos x = sum_{n >= 1} (-1)^{n-1} 2 n x^{2n+1} / (2n + 1)!` yields `W(x) = 1 - x^2 / 10 + x^4 / 280 - x^6 / 15120 + x^8 / 1330560 - x^10 / 172972800 + ...`. By Parseval's theorem for an isotropic field with power spectrum `P(k) = A k^{n_s} T(k)^2` at `z = 0`, the variance is `sigma_8^2 = (1 / (2 pi^2)) integral_0^infty k^2 P(k) W(8 k)^2 dk = (A / (2 pi^2)) integral k^{n_s + 3} T(k)^2 W(8 k)^2 d(ln k)`.
Steps: check `amplitude >= 0` and `n_s` finite; validate transfer arguments once with `transfer_eh98(1, om, omega_b, h, t_cmb)`. Compute `unit_variance` in `f64` for both `f32` and `f64` callers (the `f32` integration rule does not reach tolerance on the oscillating window): integrate `k^{n_s + 3} T(k)^2 W(8 k)^2` over `u = ln k` from `ln(1e-5)` to `ln(30)` split into 512 equal pieces using the crate integration rule, using the 6-term Taylor polynomial for `W(x)` when `x < 0.5` and the closed form otherwise; divide the sum by `2 pi^2`, convert to `T`, and return `sqrt(amplitude * unit_variance)` checked finite.
Range and errors: `InvalidInput` for `amplitude`, `n_s`, `omega_b`, or `t_cmb`; `NoValue` or `NoConvergence` from the integral. The finite band `[1e-5, 30] h/Mpc` is validated near `n_s = 1`; omitted tails are not bounded for arbitrary `n_s` or extreme densities.

## amplitude_from_sigma8
Calculates: the power-spectrum amplitude `A = sigma8^2 / unit_variance` in `(Mpc/h)^(3 + n_s)` that produces the requested `sigma8` at `z = 0`.
Derivation: direct algebraic inverse of `sigma8 = sqrt(A * unit_variance)` from `sigma8_from_amplitude`.
Steps: check `sigma8 > 0` (finite); compute `v = unit_variance(c, n_s, omega_b, t_cmb)`; return `NoValue` if `v <= 0`; return `sigma8 * sigma8 / v` checked finite.
Range and errors: `InvalidInput` for `sigma8 <= 0` or invalid `n_s`, `omega_b`, `t_cmb`; `NoValue` or `NoConvergence` from `unit_variance`.
