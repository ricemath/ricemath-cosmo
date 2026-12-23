Run notes: findings were the pyo3 stub test, ty stub errors, and the noqa lint.
The stub now lists every function of python/pyo3/src/functions.rs with matching parameter names (checked by script).
Removed the forbidden noqa in python/pyrmathcosmo/_functions.py (plain `evaluate.__doc__ =`).
ruff check, ruff format and tools/lint/check_lints.py pass. Next: python/tests, then commit.
