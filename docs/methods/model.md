# Methods: model

Starting equations are those of `docs/methods/hubble.md`. The density parameters satisfy `om0 + or0 + ok0 + ode0 = 1` (the Friedmann equation at `z = 0`).

## Radiation::new
Stores the temperature `t_cmb0` (K) and the effective neutrino number `n_eff`. No check here (the model constructors check). Definition: a record.

## Cosmology::flat
Calculates: a flat model. Steps: `h0` above 0, `om0` at least 0, the dark energy numbers finite, `t_cmb0` and `n_eff` at least 0. The photon density is `ogamma0 = K T^4 / h0^2`, computed as `K (T^2 / h0)^2` so `f32` does not underflow; `onu0 = n_eff * (7/8)(4/11)^(4/3) * ogamma0`. Then `ode0 = 1 - om0 - (ogamma0 + onu0)`; a negative or NaN `ode0` gives `InvalidInput` (name `om0`). `ok0 = 0`.
Gap: `K` uses `G` and the neutrino ratio is a textbook value; neither was read, so the function is not complete.

## Cosmology::new
Calculates: a model with a given `ode0`. Same checks and radiation values as `Cosmology::flat`, `ode0` at least 0, and `ok0 = 1 - om0 - ode0 - (ogamma0 + onu0)`. Same gap.

## Cosmology accessors
`h0`, `om0`, `ode0`, `ogamma0`, `onu0`, `ok0`, `dark_energy`, `radiation`, `is_flat` return the stored value. `or0` returns `ogamma0 + onu0`. No error. Definition: a getter.
