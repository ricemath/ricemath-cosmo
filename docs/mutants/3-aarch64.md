Previously uncaught: 27; killed by this row: 25; equivalent: 0 (2 unviable).

Locations refer to `src/simd/aarch64.rs`; production lines are unchanged.

Why they were not caught: the module is compiled only for `target_arch = "aarch64"` with NEON
(`src/simd/mod.rs`). On an x86-64 host every mutant of this file builds and leaves the tests
unchanged, so cargo-mutants reports it as missed. The mutants must be run for the aarch64 target,
for example under QEMU user emulation:

```sh
cargo mutants -p ricemath-cosmo -f src/simd/aarch64.rs --no-shuffle -j 4 \
  -o target/mutants-aarch64 --features simd -C=--offline \
  -C=--target=aarch64-unknown-linux-gnu \
  -C=--config=target.aarch64-unknown-linux-gnu.linker=\"aarch64-linux-gnu-gcc\" \
  '-C=--config=target.aarch64-unknown-linux-gnu.runner=["qemu-aarch64","-L","/usr/aarch64-linux-gnu"]' \
  --cargo-test-arg=--lib
```

## Unviable (not equivalent; they do not compile)

| Location | Mutation | Checkable reason |
| --- | --- | --- |
| 5:5 | `rest` body to `Vec::leak(vec![Default::default()])` | `rest<T>` has no `T: Default` bound, so the mutant does not compile. |
| 9:5 | `rest_mut` body to `Vec::leak(vec![Default::default()])` | `rest_mut<T>` has no `T: Default` bound, so the mutant does not compile. |

## Killed

The helpers `next`, `inputs` and `bits` are test code; a change in them alters only the inputs or
the comparison of `double_matches_scalar` and `single_matches_scalar`, which still agree. New
tests in the `#[cfg(test)]` module now pin each helper.

| Location | Mutations killed | Regression and observable difference |
| --- | --- | --- |
| 5:5 | `rest` to `Vec::leak(Vec::new())` (1) | `rest_bounds`; `double_matches_scalar`; `tests/mutants_3_aarch64.rs` checks exact `E`, `1/E`, `H` for lengths 0 to 9 and 150. |
| 9:5 | `rest_mut` to `Vec::leak(Vec::new())` (1) | Same tests: no lane is written, so the exact batch values are not produced. |
| 164:9 | `next` to `0`, `1` (2) | `next_is_xorshift_13_7_17` asserts the first three outputs from seed 1 (exact 64-bit integer arithmetic). |
| 164:12, 165:12, 166:12 | `^=` to `&=`, `|=` (6) | `next_is_xorshift_13_7_17`: each change alters at least one of the three pinned outputs. |
| 164:18, 165:18, 166:18 | shift direction reversed (3) | `next_is_xorshift_13_7_17`: each change alters at least one of the three pinned outputs. |
| 171:9 | `inputs` to `vec![]`, `vec![0.0]`, `vec![1.0]`, `vec![-1.0]` (4) | `inputs_shape` asserts the length 64 and the special values. |
| 172:29 | delete `-` of `-0.0` (1) | `inputs_shape` asserts the bits `0x8000_0000_0000_0000` at index 1. |
| 177:53 | `&` to `^`, `|` (2) | `inputs_shape`: the sign or exponent bits leak, giving a negative value or NaN. |
| 177:78 | `%` to `+`, `/` (2) | `inputs_shape`: random values must be finite, positive and below `1e6`. |
| 219:9 | `bits` to `vec![]`, `vec![0]`, `vec![1]` (3) | `bits_maps_nan_to_max` asserts the bits of `1.0`, `2.0`, NaN and `-0.0`. |
