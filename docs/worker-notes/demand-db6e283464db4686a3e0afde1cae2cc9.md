Plan: no cobol/ exists yet; write it (copybooks, a fixture-replay test, run script, README), add gate step, fix Languages lines (check_pages.py already lists COBOL).
- probe: cobc installed; gate fails only on Languages lines. Next: probe COMP-1/COMP-2 by value.
- cobc 3.1: dynamic names >31 fail, static calls drop float (no prototype) -> shim cobol/c/rmcosmo_f32.c. Replay 17998 rows, 0 failed. Next: full gate.
- 2026-12-17T16:37:44Z launcher: no commit for 60 s; 490 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, .gitignore, .scratch/examples.json, .scratch/gate.log, .scratch/gen.py, .scratch/gen_test.py, .scratch/old_README.md, .scratch/out.txt, .scratch/readme.tpl, .scratch/split.py, .scratch/tb-check.sh.
