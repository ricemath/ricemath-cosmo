I will inspect the Excel API, its replay tests, and the language coverage rules.
I will resolve the 28 assigned gaps with existing names, implementations, or supported technical exclusions.
I will regenerate only the affected outputs and run focused Excel and documentation checks.
The full gate is reserved for the factory, per the session instruction.
The first coverage test fails as expected; the existing worksheet API has no settings handles, and its wasm named-set result omits asymmetric errors and catalog enumeration. I will add the supported named-set model conversion and document those ABI limits.
The wasm build passed; the coverage generator removed all assigned names. SET_PARAMS and 27 explicit exclusions are written. I am running the replay, formatting, type, and page checks and fixing any generated-output mismatch.
