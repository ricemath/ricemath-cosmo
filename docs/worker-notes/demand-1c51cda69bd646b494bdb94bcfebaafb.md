Continue the existing models lint refactor and resolve the reported type errors without changing arithmetic.
Read the plan and provenance, inspect the retained implementation, and establish focused failing checks.
Update only the generator source hash after source edits; keep every fixture byte-identical.
Run focused lint/type checks and the declared gate, investigating the retained Perl failure if it recurs.
Reproduced Pyright optional-value failures; strict Ruff already passes. No new function is needed; preserve existing model and integration invariants with type casts.
