Continue the models lint cleanup at the retained source head, preserving API and arithmetic.
Inspect the existing implementation and function-count finding before making a minimal correction.
Reproduce the retained gate failure and run the declared gate after focused validation.
Keep generator changes limited to models.py and its computed MANIFEST source hash.
Focused checks pass: strict ruff for models.py, fixture hashes and lint-standard checker; full gate is running. The retained models implementation adds annotations to existing functions, so I am checking the bloat report against the original AST.
