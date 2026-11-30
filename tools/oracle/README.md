# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy (system Python is enough; no virtual
environment). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `models.py` | The only Python text of the oracle: the constants, the models of the fixtures, the bad constructor inputs, the redshift grid, and the class `Oracle` with the model functions in mpmath: route O (`mpmath.quad` in `x = ln(1 + z)`), route S (the same integrals over the scale factor with a geometric split) and the closed forms. Also the nodes of the 8-point Gauss-Legendre rule. |
| `mirror.py` | A float64 and float32 mirror (numpy) of the methods of the crate and of the stub module docs. It sets the tolerance factor `k` of each fixture row. It is not code under test. |
| `gen_fixtures.py` | Writes `constants.tsv`, `models`, `values` and `inverse` (each `.tsv` and `_f32.tsv`), `src/generated/gauss.rs` and `MANIFEST`. It stops when routes O and S differ, when a closed form differs, when the mirror and the oracle differ on where a function has a value, or when `src/constants.rs` differs from the oracle constants. Route X comes from `scipy.integrate.quad`. |

Run from the repository root (about 2 minutes):

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `models.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.
