Previously not caught: 27; caught on AArch64 at this head: pending validation; equivalent: 0.

The supplied command uses default features and the host target. The module is compiled only
with `simd`, `target_arch = "aarch64"` and `target_feature = "neon"`. A host miss is therefore
an execution-coverage gap, not an equivalent mutant. No production change can make a
host-only run exercise this module within this tests-only row.

All helpers are private, so the regression tests belong to the existing test module in
`src/simd/aarch64.rs`. No integration test duplicates the existing public batch coverage in
`tests/mutants_3_aarch64.rs`. New checks cover borrowed storage and write-through, zero and
basis states, input prefixes and bounded varied tails, and IEEE classes independently of
the comparison adapter. The pre-existing helper checks also remain active.

Each row below is non-equivalent on AArch64. Locations refer to the supplied list; the helper
bodies retain their original line numbers. The reason states the observable distinction.

| Location | Mutation | Reason |
| --- | --- | --- |
| `rest:5` | return empty slice | A nonempty suffix must retain its elements and its original storage address. |
| `rest:5` | return one default element | The suffix starting at zero has four distinct nondefault elements in the storage test. |
| `rest_mut:9` | return empty slice | The nonempty mutable suffix must retain its original storage address and permit write-through. |
| `rest_mut:9` | return one default element | Writing the first element must update the corresponding element of the original array. |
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
