This attempt fixes the reported Pyright optional-subscript finding in the C number-form generator.
I will validate the regular-expression match before using its capture, preserving valid generated output.
I will run focused generator and lint checks; the whole gate is reserved for factory validation.
Added an explicit missing-match error before reading the key capture; Pyright, Ruff, generator --check and lint-policy checks pass. Focused C number-form tests are running next.
mw-test failed because it passed Python collection flags to Cargo; direct focused Cargo tests passed all 192 number-form cases. Rustfmt and C API Clippy passed; valid and malformed key parsing checks passed.
Finished the optional-match lint fix with unchanged generated files. Focused number-form checks and C fixture replay passed; full gate remains for factory validation as instructed.
