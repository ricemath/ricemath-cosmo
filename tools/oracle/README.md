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

To reproduce the checked-in tables, keep Python 3.14.4, mpmath 1.3.0, numpy 2.3.5 and scipy
1.16.3 fixed, and pass `--date 2026-11-30` to the command above. Check the installed versions
before running; the output header records them. For a formatting-only emitter change, compare
all generated fixture bytes with the original files and compare the binary64 and binary32 table
values before accepting the regenerated table and manifest. Do not change package versions to
make regeneration run.

A change of `models.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.

`--density K` is an integer, default 1: the generator keeps today's redshift, pair and inverse points and inserts points between them so each of those samples has K times the rows. When K is greater than 1, `--out DIR` is required and the files are written only there, never over `tests/fixtures/`; the header of each file states the density, and the tolerance rules stay the same.
