Continue the retained root release-file implementation and preserve its acceptance criteria.
Read the repository plan and rules, then reproduce the reported lint gate failure.
Fix the release validation within the authorized paths and run focused checks and the full gate.
Keep owner metadata empty and retain pinned CI actions without publishing or changing git metadata.
Reproduced the six Ruff violation categories; regression tests first failed against the gate step. Moved the helper into that step, removed the extra Python file, and focused tests plus lint-standard validation now pass.
