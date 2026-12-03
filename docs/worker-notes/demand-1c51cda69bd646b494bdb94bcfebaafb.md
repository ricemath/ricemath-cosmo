Continue the models lint cleanup at the retained source head, preserving API and arithmetic.
Inspect the existing implementation and function-count finding before making a minimal correction.
Reproduce the retained gate failure and run the declared gate after focused validation.
Keep generator changes limited to models.py and its computed MANIFEST source hash.
Focused checks pass: strict ruff for models.py, fixture hashes and lint-standard checker; full gate is running. The retained models implementation adds annotations to existing functions, so I am checking the bloat report against the original AST.
Verified current models.py has 28 function definitions; strict lint passes without adding helper functions. Retained gate has passed clippy and is progressing through fixture replay tests.
The base diff pairs each changed function definition with its existing definition (including __init__ to __post_init__); the owner annotation waiver applies. No function or API removal is warranted by the bloat counter.
