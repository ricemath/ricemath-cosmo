# Worker notes: demand-26e1bfb9d6f34dbeaddfa3976e08cfc0 (COSMO-SETS-AND-HALOS-C-BINDINGS)

Plan:
1. Read docs/expansion/named-parameter-sets-rs.md and docs/expansion/halo-functions-rs.md to get the exact list of Rust functions for named parameter sets and halos.
2. Inspect existing C API exports, tests, and generators in capi/, csharp/, java/, r/, matlab/ and docs/pages/.
3. Implement C exports (capi/ + capi/include/ricemath_cosmo.h + C tests), then C#, Java, R, MATLAB/Octave, and website/doc updates in order, committing after each language.
4. Run focused tests and relevant gate checks (not the full tools/gate.sh) after each stage.
