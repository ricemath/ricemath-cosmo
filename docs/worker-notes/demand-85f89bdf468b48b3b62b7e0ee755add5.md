I’ll inspect the existing Python stub parity implementation and the failing focused tests.
I’ll keep edits inside the task’s Python/test/tool/docs/changelog scope.
I’ll repair the analyzer and add/adjust only the minimum tests needed for the three copied-stub cases.
I’ll run targeted package tests and relevant formatting/check steps; the full gate is intentionally too long for this session.
The AST helper checks only direct constants for IntEnum values, but the failure likely comes from package exports that are imported dynamically or class descriptors. I’m reproducing with the built test setup; existing source already includes the intended parameters getter and three mutation probes.
- 2026-12-27T12:34:04Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-85f89bdf468b48b3b62b7e0ee755add5.md.
Rebuilt the release wheel and reproduced the Python 3.14 ast.TypeAlias failure. Fixed alias-name normalization and runtime parity handling; focused package tests now pass 9/9. Next I’m checking ctypes coverage, simplifying the AST field helper, then running the Python focused checks and pyo3 lint/build checks.
- 2026-12-27T12:37:37Z launcher: no commit for 60 s; 335 s elapsed. Files changed so far: docs/worker-notes/demand-85f89bdf468b48b3b62b7e0ee755add5.md, python/pyo3/tests/test_package.py.
