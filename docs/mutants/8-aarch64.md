Previously not caught: 27; killed by tests at this head: 25; equivalent: 0; compiler-rejected: 2.

The supplied command uses default features and the host target. The module is compiled only
with `simd`, `target_arch = "aarch64"` and `target_feature = "neon"`. A host miss is therefore
an execution-coverage gap, not an equivalent mutant. No production change can make a
host-only run exercise this module within this tests-only row.

All helpers are private, so the regression tests belong to the existing test module in
`src/simd/aarch64.rs`. No integration test duplicates the existing public batch coverage in
`tests/mutants_3_aarch64.rs`. New checks cover borrowed storage and write-through, zero and
basis states, input prefixes and bounded varied tails, and IEEE classes independently of
the comparison adapter. The pre-existing helper checks also remain active.

Each row below is non-equivalent on AArch64; the two generic default-element replacements
are rejected by compilation. Locations refer to the supplied list; the helper
bodies retain their original line numbers. The reason states the observable distinction.

| Location | Mutation | Reason |
| --- | --- | --- |
| `rest:5` | return empty slice | A nonempty suffix must retain its elements and its original storage address. |
| `rest:5` | return one default element | The replacement requires `T: Default`, but `rest<T>` has no such bound, so an AArch64 build rejects it. |
| `rest_mut:9` | return empty slice | The nonempty mutable suffix must retain its original storage address and permit write-through. |
| `rest_mut:9` | return one default element | The replacement requires `T: Default`, but `rest_mut<T>` has no such bound, so an AArch64 build rejects it. |
| `tests::next:164` | return 0 | A nonzero basis state must have a nonzero image under an invertible xor-shift. |
| `tests::next:164` | return 1 | Zero must map to zero and the returned value must equal the updated state. |
| `tests::next:164` | `^=` to `&=` | The exact seed-one sequence differs and a basis state can collapse to zero. |
| `tests::next:164` | `^=` to `\|=` | The exact seed-one sequence differs when overlapping set bits must cancel. |
| `tests::next:164` | `<<` to `>>` | The exact seed-one sequence changes when the first shift changes direction. |
| `tests::next:165` | `^=` to `&=` | The exact seed-one sequence differs and a basis state can collapse to zero. |
| `tests::next:165` | `^=` to `\|=` | The exact seed-one sequence differs when overlapping set bits must cancel. |
| `tests::next:165` | `>>` to `<<` | The exact seed-one sequence changes when the middle shift changes direction. |
| `tests::next:166` | `^=` to `&=` | The exact seed-one sequence differs and a basis state can collapse to zero. |
| `tests::next:166` | `^=` to `\|=` | The exact seed-one sequence differs when overlapping set bits must cancel. |
| `tests::next:166` | `<<` to `>>` | The exact seed-one sequence changes when the last shift changes direction. |
| `tests::inputs:171` | return `vec![-1.0]` | The requested prefix length and positive-zero first element must be preserved. |
| `tests::inputs:171` | return `vec![0.0]` | A zero-length request must be empty and longer requests must have their requested length. |
| `tests::inputs:171` | return `vec![1.0]` | The first element must have the exact positive-zero representation. |
| `tests::inputs:171` | return `vec![]` | Nonzero requested lengths must produce that many elements. |
| `tests::inputs:172` | delete unary `-` | The second prefix element must have the exact negative-zero representation. |
| `tests::inputs:177` | `&` to `^` | The generated tail must remain finite, nonnegative and below one million. |
| `tests::inputs:177` | `&` to `\|` | The generated tail must remain finite, nonnegative and below one million. |
| `tests::inputs:177` | `%` to `+` | Adding one million violates the strict upper bound on every nonnegative generated value. |
| `tests::inputs:177` | `%` to `/` | Division leaves large generated values outside the strict upper bound on the tail. |
| `tests::bits:219` | return `vec![0]` | The adapter must preserve empty input length and distinguish nonzero representations. |
| `tests::bits:219` | return `vec![1]` | The adapter must preserve empty input length and positive-zero representation. |
| `tests::bits:219` | return `vec![]` | The adapter must preserve the order and length of nonempty input. |

There are no equivalent mutants to list. These distinctions concern test infrastructure as
well as slice helpers; a constant comparison adapter can hide differences between kernels,
so its output is checked directly against IEEE representations.

Validation uses cargo-mutants 27.1.0 with `--features simd`,
`--cargo-arg=--target=aarch64-unknown-linux-gnu`, `--cargo-arg=--lib`,
`--cargo-test-arg=simd::aarch64::tests::`, `--cargo-test-arg=--`,
`--cargo-test-arg=--skip`, and `--cargo-test-arg=matches_scalar` in addition to the
supplied package/file filters. The linker is `aarch64-linux-gnu-gcc` and the runner is
`qemu-aarch64 -L /usr/aarch64-linux-gnu`. Jobs are limited to two by repository policy.
The full gate separately runs both existing kernel comparisons.

Given distinct array elements, when suffixes at every valid offset and an out-of-range
index are requested, then storage identity and writes to the original array are preserved
(`src/simd/aarch64.rs`, `suffix_helpers_borrow_the_original_storage`).
Given zero and all 64 single-bit states, when the generator advances, then zero is fixed,
basis images are distinct and nonzero, and return values equal the updated state
(`src/simd/aarch64.rs`, `next_preserves_zero_and_distinguishes_basis_states`).
Given prefix lengths and a generated tail, when inputs are requested, then exact prefix bits,
length and finite bounded varied values are preserved (`src/simd/aarch64.rs`,
`inputs_keep_special_bits_and_a_finite_bounded_tail`).
Given empty inputs and IEEE classes, when the bit adapter runs, then it preserves length,
order and non-NaN representations and canonicalizes NaNs (`src/simd/aarch64.rs`,
`bits_preserves_order_length_and_ieee_classes`).

Final AArch64 run: 27 tested, 25 caught, 2 unviable, 0 missed and 0 timeouts.
The default-feature host library-only run reports all 27 missed, as expected from the
module configuration. Neither compiler rejection nor target exclusion is equivalence.
All ten AArch64 SIMD tests passed together under QEMU before the assertion-only lint cleanup.
Final post-cleanup checks: AArch64 clippy with warnings denied passed, and all eight helper
tests passed under QEMU in 0.10 seconds total. Workspace tests, host no_std tests and
doctests passed; the full gate had not finished within the session at the last check.
