# Expansion after release 0.1: scoped candidates

Scope plan for `ricemath-cosmo` (shelf row ASTRO-3). It writes no code. Inputs read: `PLAN.md` (scope and the
list "Later, not in 0.1"), `PROVENANCE.md`, `spec/` (19 files), the `pub use` lines of `src/lib.rs`.

SKIPPED: download of the upstream package `astropy.cosmology` at a pinned version. The project rules forbid
network tools in this session, and `PROVENANCE.md` records that no astropy text was read. Upstream names in
the table come from the public documentation index as the author knows it; no upstream code or docstring was
read, none is ported, and each name must be checked against the pinned version before a row starts.

## State of the plan list (checked against the base)

PLAN.md "Later, not in 0.1" was written before some later rows. The base already holds `growth_factor` and
`growth_rate` (`density`, Lambda only, no radiation), `particle_horizon`, `sound_horizon` (`transverse`),
`comoving_volume_between` (see `spec/volume_between.yaml`) and the batch forms `e_function_batch`,
`inv_e_function_batch`, `hubble_parameter_batch`. These are not candidates. Left on the list: massive
neutrinos, recombination, named parameter sets, redshift below 0, unit types, an astropy comparison.

## Legend

- Kind: C convenience, S sibling, A adjacent. Owner: the crate that should hold an adjacent topic.
- Oracle route as in `spec/`: O (mpmath, 60 digits), X (scipy or numpy float64), P (properties).
- Size: rows of size m for the Rust function with spec, oracle and fixtures (`R`); `+B` = each function in
  the done bar adds binding work (C, wasm, Go, ctypes, pyo3), about 2 rows for a small group.
- Licence: "none" means the formula is a textbook definition and no code is ported. Papers carry no code
  licence; their text must be read before a spec cites a locator (AGENTS.md rule 4.2).

## Candidates

| # | Kind | Name and sketch | Why a user wants it (source) | Source and licence | Route | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | C | `arcsec_per_kpc_proper(c, z)`, `arcsec_per_kpc_comoving(c, z)` `-> Result<T, Error>` | Imaging users have a size in kpc and want the angle (frequent use; upstream has both names) | Inverse of the `scale` formulas; none | O, P | 1 R + B | Nothing new |
| 2 | C | `lookback_distance(c, z)` `-> Result<T, Error>`, Mpc | Light-travel distance in Mpc next to the lookback time (upstream name `lookback_distance`) | `D_H * t_L / t_H`; astropy BSD-3, not read; none | O, P | 1 R + B | Nothing new |
| 3 | C | `redshift_at_angular_diameter_distance(c, value) -> Result<(T, Option<T>), Error>` | Lens and cluster users have `D_A`, not `z` (frequent use; the upstream helper `z_at_value` is general) | `D_A` is not monotonic: two roots | O, P | 2 R + B | Owner decision on two roots; solver change in `inverse.rs` |
| 4 | C | `redshift_at_comoving_volume(c, value) -> Result<T, Error>` | Survey designers have a volume and want the depth (textbook) | Inverse of `volume`; none | O, P | 1 R + B | Nothing new (solver exists) |
| 5 | C | `comoving_distance_h(c, z)`, `luminosity_distance_h(c, z)`: Mpc/h units (`D * h`) | Large-scale-structure papers state distances in Mpc/h (frequent use) | `h = H0 / 100`; none | O, P | 1 R + B | Decision: a unit variant of the name or a scale helper |
| 6 | C | `Cosmology::flat_physical(h0, omega_m_h2, dark_energy, radiation)` and `omega_b_h2` forms | Papers give `omega_m h^2`, `omega_b h^2`, not `omega_m` (frequent use) | Definitions; none | P | 1 R | Edits `model.rs` (a row of its own); no new oracle |
| 7 | C | `comoving_distance_batch`, `luminosity_distance_batch`, `angular_diameter_distance_batch` | Catalogue code evaluates 10^5 redshifts per call (frequent use; `batch.rs` holds the Hubble forms only) | Same integrals; none | O, P | 2 R + B | Decision: lane-wise errors as in `batch.rs`; speed test (guardrail: under 1 minute) |
| 8 | S | `absorption_distance(c, z)` | Quasar absorption-line counts use `dX/dz = (1+z)^2 / E(z)` (upstream name `absorption_distance`) | astropy BSD-3, not read; the integral is a definition; none | O, X, P | 1 R + B | Nothing new. PLAN.md gave no reason (not listed) |
| 9 | S | `cmb_temperature_at(c, z)`, `neutrino_temperature_at(c, z)` `-> Result<T, Error>`, K | Radiative transfer and SZ users need `T(z) = T0 (1+z)` (upstream names `Tcmb`, `Tnu`) | Definitions; none | O, P | 1 R + B | Nothing new |
| 10 | S | `omega_neutrino` and `E(z)` with massive neutrinos: `Radiation` gets `m_nu` | Real surveys fix the neutrino mass sum. PLAN.md reason: "no source of their density formula was read". Holds: still true | A paper or text that gives the Fermi-Dirac density; none yet read | O (new quadrature), P | 4 R + B | Owner choice of source; read it; new oracle in `models.py`; `Radiation`, `model.rs` and all fixtures change; fixture regeneration by the owner |
| 11 | S | `growth_factor` for wCDM, w0wa, curved and with radiation (ODE or integral) | The base has Lambda with `or0 = 0` only; dark-energy users need `w != -1` (textbook) | Linear perturbation equation; Heath (1977) is cited by `spec/growth.yaml` with `read: none`; none | O (mpmath ODE), X (`solve_ivp`), P | 2 R + B | Read a source; new oracle; `InvalidInput c` rule of the spec changes |
| 12 | S | `redshift_recombination(c, ob0)`, `redshift_drag(c, ob0)` fitting formulas | The base has `sound_horizon`, which needs the end redshift from the user. PLAN.md reason: "recombination and the sound horizon" later; the horizon part is done, the redshift part is not. Partly holds | Fitting-formula papers (Hu and Sugiyama; Eisenstein and Hu): none read | O, P | 1 R + B | Read the paper; the formulas are fits, so the accuracy claim is the paper's, not the crate's |
| 13 | S | Named parameter sets: `planck_2018()`, `wmap_9yr()` as `Cosmology` constructors | Users compare with a survey without typing values (upstream has realizations) | Published tables; each paper has its own terms. The upstream data table is astropy BSD-3 | P | 1 R | Owner check of terms; source must be read; "never type a value": values come from a generator that reads the paper table. PLAN.md reason: "terms and values need a source that was read". Holds |
| 14 | S | Redshift below 0 (`-1 < z < 0`): the same functions for the future | Future-universe plots. PLAN.md reason: not given. Design point C3 makes `z < 0` an `InvalidInput` | Same integrals | O, P | 2 R | Owner decision: C3 and fixtures change; low demand |
| 15 | S | Comparison with astropy values (validation only, no new function) | An independent package route: PLAN.md adjustment 5. Still holds: no package here | astropy BSD-3 as a value source; add a row to `PROVENANCE.md` first | X | 1 R | A session with the package; no code read; a new generator file `tools/oracle/` |
| 16 | A | Unit types for distances, times, densities | Safer API (PLAN.md reason: not in 0.1). Holds: `no_std`, `libm` only, no dependency | none | none | not sized | Other crate: a units crate of the catalog (owner names it); decision on a dependency |
| 17 | A | `halo_radius(c, mass, z, delta)`, `halo_mass(c, radius, z, delta)` for overdensity `delta` times the critical density | Halo and cluster work defines `M_delta` (textbook definition `M = 4 pi / 3 delta rho_c R^3`) | Definition; none | O, P | 1 R + B | Owner: this crate for the critical-density form; mean-density and virial `delta(z)` forms to a large-scale-structure crate |
| 18 | A | `critical_surface_density(c, z_lens, z_source)` | Lensing needs `c^2 D_s / (4 pi G D_l D_ls)` (textbook) | Definition, uses `angular_diameter_distance_between`; none | O, P | 1 R + B | Owner: a lensing crate would own more; unit decision (kg/m^2 or Msun/pc^2) |

## Ranked list (best use to size first)

1. `arcsec_per_kpc` (#1): `proposed/arcsec_per_kpc.yaml`. Decide: the name pair and the small-angle rule (as in `scale`).
2. `lookback_distance` (#2): `proposed/lookback_distance.yaml`. Decide: the name against `comoving_distance` at the same `z`, and the unit (Mpc).
3. `cmb_temperature_at` (#9): `proposed/temperature_at.yaml`. Decide: whether `Tnu` is zero when `n_eff = 0`.
4. `absorption_distance` (#8): `proposed/absorption_distance.yaml`. Decide: the normalisation (`dX/dz` form above) and the owner's wish for a quasar-line use.
5. `redshift_at_comoving_volume` (#4): `proposed/redshift_at_comoving_volume.yaml`. Decide: the tolerance factor `k` (inverse rows use 256 and no mirror).
6. `halo_radius` (#17): `proposed/halo_radius.yaml`. Decide: which crate owns it, and the unit of mass (kg or solar mass; a constant needs a source).
7. `critical_surface_density` (#18): `proposed/critical_surface_density.yaml`. Decide: the crate that owns it and the unit.
8. `redshift_at_angular_diameter_distance` (#3): not drafted (two roots). Decide: return both roots or the nearer one.
9. Batch distances (#7): not drafted. Decide: the error rule per lane.
10. `growth_factor` general (#11): not drafted. Decide: the source to read.
11. Recombination redshifts (#12): not drafted. Decide: which fit and its source.
12. `h` units (#5) and physical constructors (#6): not drafted. Decide: the name rule.
13. Massive neutrinos (#10): not drafted. Decide: the source and the regeneration of all fixtures.
14. astropy comparison (#15): not drafted. Decide: when a session with the package exists.
15. Named sets (#13): not drafted. Decide: the terms, owner check.
16. Redshift below 0 (#14): not drafted. Decide: the change to C3.
17. Unit types (#16): not drafted. Decide: the owning crate.

Each draft spec has `status: proposed`. They are in `docs/sverif/proposed/`, not in `spec/`, so
`tools/check_specs.py` does not check them. A row that starts one moves it to `spec/` and sets the status.
