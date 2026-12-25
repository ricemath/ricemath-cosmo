# Methods: halo_relations

The sets are public constants. Each holds a key, a citation text, the coefficients, a redshift range and a halo definition. No function has a default set.

## concentration_relation_keys
Returns the static list of the keys of the concentration relations (three). Definition: a list.

## concentration_relation
Finds the relation with the key by a linear search; `None` when there is none. Definition: a lookup.

## multiplicity_set_keys
Returns the static list of the keys of the multiplicity sets (one). Definition: a list.

## multiplicity_set
Finds the set with the key by a linear search; `None` when there is none. Definition: a lookup.

## halo_concentration
Calculates: the median concentration `c(M, z)` of a relation; mass in `M_sun/h`.
Steps: `M` finite and above 0 and `z` finite and at least 0 (`InvalidInput`). With `ratio = M / pivot` and `1 + z`:
- Power law (Duffy et al. 2008): `c = A ratio^B (1+z)^D` with `A, B, D` of the set.
- Log-linear (Dutton and Maccio 2014): `a(z) = a_inf + (a_0 - a_inf) exp(-k z^p)`, `b(z) = b_0 + b_1 z`, `c = 10^(a(z) + b(z) log10(ratio))`.
A result that is not finite gives `NoValue`. Outside the redshift range of a set the code gives the value of the equation. The scatter and the coefficient errors are not used.
Source: Duffy et al. (2008), Table 1 (coefficients), Dutton and Maccio (2014), Eqs. 8 to 13 (formula and coefficients), as named in the citation of each set; read directly, as the module doc states.

## halo_multiplicity
Calculates: `f(sigma, z) = A (1+z)^ea [ (sigma / b)^-a2 + 1 ] exp(-c / sigma^2)` with `A`, `a2`, `b`, `c` each scaled by `(1+z)` to its own exponent from the set.
Steps: `sigma` finite and above 0, `z` finite and at least 0. When `c / sigma^2` is above 800 the result is 0 without the power (the exponential is 0 in both types). A result that is not finite gives `NoValue`.
Source: Tinker et al. (2008), Table 2 and Eqs. 2, 3, 5 to 8, as the citation of the set says; read directly.
