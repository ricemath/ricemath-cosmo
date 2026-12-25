# Methods: parameter_sets

Each set is a public constant with a key, a citation, a table name and the numbers of that table, each with its standard deviation. Numbers are never mixed between columns or papers. The sets are Planck 2018 (two columns of Table 2), Planck 2015 (Table 4) and WMAP 9-year (Table 4); they were read directly (see `PROVENANCE.md`).

## CosmologySet::ob0
Calculates: `Omega_b = (Omega_b h^2) / h^2` with `h = h0 / 100`. Definition of the quantity `Omega_b h^2` of the papers.

## CosmologySet::radiation
Returns `Radiation::new(t_cmb0, n_eff)` when the set has both numbers, else `None`.

## cosmology_set_keys
Returns the static list of the four keys. Definition: a list.

## cosmology_set
Finds the set with the key; the error `InvalidInput` (name `key`) when there is none. Definition: a lookup.

## cosmology_from_set
Calculates: `Cosmology::flat(h0, om0, Lambda, radiation)` with the values of the set and the given radiation (none when the caller gives none).

## measured_cosmology_from_set
Calculates: the same model with the standard deviations of the set kept for the uncertain functions (the measured form of `cosmology_from_set`). See `src/parameter_sets.rs`.
