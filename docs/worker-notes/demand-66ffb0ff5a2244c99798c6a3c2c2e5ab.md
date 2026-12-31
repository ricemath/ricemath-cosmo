This attempt fixes the reported Pyright optional-subscript finding in the C number-form generator.
I will validate the regular-expression match before using its capture, preserving valid generated output.
I will run focused generator and lint checks; the whole gate is reserved for factory validation.
Added an explicit missing-match error before reading the key capture; Pyright, Ruff, generator --check and lint-policy checks pass. Focused C number-form tests are running next.
