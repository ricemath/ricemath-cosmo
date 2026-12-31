I will inspect the number-form index and C generator before making changes.
I will preserve existing C signatures and generate forms from the shared index.
I will check the affected language coverage and run focused C tests and lint steps.
The full gate is reserved for the factory run by the session instructions.
- 2026-12-31T17:44:53Z launcher: no commit for 60 s; 155 s elapsed. Files changed so far: capi/tests/number_forms.rs, docs/worker-notes/demand-66ffb0ff5a2244c99798c6a3c2c2e5ab.md.
The shared list is present and contains rounded scalar forms; native C f32 forms already exist. Added the first failing C ABI boundary test before implementation.
- 2026-12-31T17:47:26Z launcher: no commit for 61 s; 307 s elapsed. Files changed so far: capi/include/ricemath_cosmo.h, capi/src/lib.rs, capi/src/number_forms.rs, capi/src/number_forms.rs.inc, capi/tests/number_forms.rs, capi/tests/number_forms_generated.rs, docs/c-number-form-exceptions.md, docs/worker-notes/demand-66ffb0ff5a2244c99798c6a3c2c2e5ab.md, tools/gate.d/12-number-forms.sh, tools/gen_c_number_forms.py.
Generated scalar exports and per-function examples; the first compile exposed the existing model type distinction in rounded f32 forms, which the generator now preserves. Updated language exception lists and generators to keep their existing wrappers unchanged.
- 2026-12-31T17:48:57Z launcher: no commit for 60 s; 399 s elapsed. Files changed so far: capi/include/ricemath_cosmo.h, capi/src/lib.rs, capi/src/number_forms.rs, capi/src/number_forms.rs.inc, capi/tests/number_forms.rs, capi/tests/number_forms_generated.rs, csharp/README.md, csharp/not-in-this-package.tsv, csharp/tests/Program.cs, docs/c-number-form-exceptions.md, docs/language-coverage.md, docs/worker-notes/demand-66ffb0ff5a2244c99798c6a3c2c2e5ab.md.
