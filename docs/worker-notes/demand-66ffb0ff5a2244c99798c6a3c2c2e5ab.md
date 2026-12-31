I will inspect the number-form index and C generator before making changes.
I will preserve existing C signatures and generate forms from the shared index.
I will check the affected language coverage and run focused C tests and lint steps.
The full gate is reserved for the factory run by the session instructions.
- 2026-12-31T17:44:53Z launcher: no commit for 60 s; 155 s elapsed. Files changed so far: capi/tests/number_forms.rs, docs/worker-notes/demand-66ffb0ff5a2244c99798c6a3c2c2e5ab.md.
The shared list is present and contains rounded scalar forms; native C f32 forms already exist. Added the first failing C ABI boundary test before implementation.
