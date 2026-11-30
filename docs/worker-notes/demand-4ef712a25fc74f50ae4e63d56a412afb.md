# COSMO-DENSITY-PARAMETERS-AND-DARK-ENERGY

Implement the 8 density functions in src/density.rs from the module doc and specs, matching hubble.rs style (check_z, scaled, value).

Write tests/density.rs first (replay counts plus route P a–d), then the functions, then set spec status to implemented.

Run tools/gate.sh. Do not edit fixtures, common, tools, or other modules.

Next: read hubble.rs, specs, and tests/hubble.rs so the formulas and test shape match.
Read hubble.rs, model.rs (scaled_e2, dark_energy_term), specs, replay helper, and the oracle mirror. Formulas and operation order are fixed by the module doc and mirror.py.
Next: write tests/density.rs and src/density.rs, set the three spec statuses to implemented, run cargo test --test density.
Wrote src/density.rs (scaled plus the eight functions), tests/density.rs (replay counts and route P) and set the three spec statuses to implemented.
Next: cargo fmt, then cargo test --offline --locked -j 2 density.
- 2026-11-30T14:15:20Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-4ef712a25fc74f50ae4e63d56a412afb.md.
- 2026-11-30T14:16:20Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-4ef712a25fc74f50ae4e63d56a412afb.md.
- 2026-11-30T14:17:20Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-4ef712a25fc74f50ae4e63d56a412afb.md.
- 2026-11-30T14:18:20Z launcher: no commit for 60 s; 270 s elapsed. Files changed so far: docs/worker-notes/demand-4ef712a25fc74f50ae4e63d56a412afb.md.
- 2026-11-30T14:19:20Z launcher: no commit for 60 s; 330 s elapsed. Files changed so far: docs/worker-notes/demand-4ef712a25fc74f50ae4e63d56a412afb.md.
- 2026-11-30T14:20:21Z launcher: no commit for 60 s; 390 s elapsed. Files changed so far: docs/worker-notes/demand-4ef712a25fc74f50ae4e63d56a412afb.md.
- 2026-11-30T14:22:21Z launcher: no commit for 60 s; 510 s elapsed. Files changed so far: docs/worker-notes/demand-4ef712a25fc74f50ae4e63d56a412afb.md.
- 2026-11-30T14:25:21Z launcher: no commit for 60 s; 690 s elapsed. Files changed so far: docs/worker-notes/demand-4ef712a25fc74f50ae4e63d56a412afb.md, spec/critical_density.yaml, spec/dark_energy.yaml, spec/density_parameters.yaml, src/density.rs, tests/density.rs.
- 2026-11-30T14:26:21Z launcher: no commit for 60 s; 750 s elapsed. Files changed so far: docs/worker-notes/demand-4ef712a25fc74f50ae4e63d56a412afb.md, spec/critical_density.yaml, spec/dark_energy.yaml, spec/density_parameters.yaml, src/density.rs, tests/density.rs.
