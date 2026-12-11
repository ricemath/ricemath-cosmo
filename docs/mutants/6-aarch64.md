Previously uncaught: 27; killed by this row: 0 new (the 25 compilable ones are already killed by row 3); equivalent: 0 (2 unviable).

Row 3 (`docs/mutants/3-aarch64.md`) already holds the tests for every mutant of this list: the
`#[cfg(test)]` module of `src/simd/aarch64.rs` pins `next`, `inputs` and `bits`, and
`tests/mutants_3_aarch64.rs` pins `rest` and `rest_mut`. This row adds `tests/mutants_6_aarch64.rs`,
which checks exact values for lengths 0 to 13 and 301 with a period of three inputs.

The module is compiled only for `target_arch = "aarch64"`. The row ran on an x86-64 host, so
cargo-mutants could not run the aarch64 mutants here; no new MISSED line could be read.

| Location | Mutation | Reason |
| --- | --- | --- |
| 5:5 | `rest` body to `Vec::leak(vec![Default::default()])` | `rest<T>` has no `T: Default` bound, so the mutant does not compile (unviable). |
| 9:5 | `rest_mut` body to `Vec::leak(vec![Default::default()])` | `rest_mut<T>` has no `T: Default` bound, so the mutant does not compile (unviable). |
