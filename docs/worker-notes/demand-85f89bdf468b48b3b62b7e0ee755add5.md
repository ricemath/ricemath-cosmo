I’ll inspect the existing Python stub parity implementation and the failing focused tests.
I’ll keep edits inside the task’s Python/test/tool/docs/changelog scope.
I’ll repair the analyzer and add/adjust only the minimum tests needed for the three copied-stub cases.
I’ll run targeted package tests and relevant formatting/check steps; the full gate is intentionally too long for this session.
The AST helper checks only direct constants for IntEnum values, but the failure likely comes from package exports that are imported dynamically or class descriptors. I’m reproducing with the built test setup; existing source already includes the intended parameters getter and three mutation probes.
