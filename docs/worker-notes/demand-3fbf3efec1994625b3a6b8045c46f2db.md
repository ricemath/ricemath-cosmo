I will inspect the Excel API, its replay tests, and the language coverage rules.
I will resolve the 28 assigned gaps with existing names, implementations, or supported technical exclusions.
I will regenerate only the affected outputs and run focused Excel and documentation checks.
The full gate is reserved for the factory, per the session instruction.
The first coverage test fails as expected; the existing worksheet API has no settings handles, and its wasm named-set result omits asymmetric errors and catalog enumeration. I will add the supported named-set model conversion and document those ABI limits.
The wasm build passed; the coverage generator removed all assigned names. SET_PARAMS and 27 explicit exclusions are written. I am running the replay, formatting, type, and page checks and fixing any generated-output mismatch.
The mw-test wrapper does not recognize Node test files here, so I used the project's Node command. A captured base-file restore was truncated by the tool; direct shell redirection restored the complete originals. The new named-set helper now lives separately from generated uncertain functions.
Type checks, strict lint, formatting, coverage checks, page checks, manifest and add-in build pass. Two replay issues were isolated: registration coverage must include the new source module, and data-driven replay must assert mapped errors for invalid redshifts. Both are corrected; the full Excel test set is rerunning.
Finished: all 32 Excel tests pass (about 1.5 seconds total); strict source/test type checks, ESLint, Prettier, metadata, manifest, build, language coverage and page checks pass. Exactly 28 assigned gap lines were removed, with no additions. The full gate remains for the factory, as required by this session.
