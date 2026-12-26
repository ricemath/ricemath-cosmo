# Worker notes: COSMO-BIBLIOGRAPHY-2-SOURCES-AND-METHODS

Goal: Complete part 2 of 2 of the sources and methods register for ricemath-cosmo.
Plan:
1. Read docs/bibliography/, tools/bibliography.py, existing docs/methods/, and the 9 target src/ modules (power_spectrum, recombination, scale, settings, time, transfer_eh98, transverse, uncertain, volume) plus their specs.
2. Add missing works (eisenstein1998, hu1996 if used) to works.toml, update functions.toml entries (removing all "next part" reasons), write docs/methods/<module>.md files, and update doc comments in src/ if appropriate.
3. Run python3 -I tools/bibliography.py --write and --check, plus focused gate checks (cargo test, clippy, check_specs, check_pages, etc.).
4. Commit early and often.

Log:
- Initialized worker notes and started reading bibliography setup and PLAN.md.
- 2026-12-26T00:36:14Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-5bcfee60fc154bdea9125b99a9637d79.md.
- 2026-12-26T00:37:14Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-5bcfee60fc154bdea9125b99a9637d79.md.
- Wrote 9 docs/methods/<module>.md files, added eisenstein1998 and hu1996 to works.toml, added all 77 part-2 entries to functions.toml, and removed all "next part" lines from docs/missing-citations.txt. Next: run tools/bibliography.py --write and --check.
- 2026-12-26T00:39:46Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: README.md, docs/bibliography/functions.toml, docs/bibliography/works.bib, docs/bibliography/works.toml, docs/methods/power_spectrum.md, docs/methods/recombination.md, docs/methods/scale.md, docs/methods/settings.md, docs/methods/time.md, docs/methods/transfer_eh98.md, docs/methods/transverse.md, docs/methods/uncertain.md.
- Ran tools/bibliography.py --write and --check (ok), check_specs.py (ok), check_pages.py (ok), check_fn_docs.py (ok), check_user_text.py (ok), check_lints.py (ok), check_fixtures.py (ok), cargo fmt --check (ok), cargo doc -D warnings (ok), cargo clippy --all-targets -D warnings (ok), tests/bibliography.rs (12/12 ok), tests/lint_standard.rs (1/1 ok), and verified src/ diff is doc-comments-only.
- Running unit and integration tests for all 9 modules (task-92). Next: run doc tests, finalize worker notes, commit.
- Unit and integration tests for all 9 modules passed (task-92, exit 0). Running doctests and no_std lib tests, then final commit.
- Doctests (248 passed) and no_std lib tests (52 passed) all green. Ready to finish.
