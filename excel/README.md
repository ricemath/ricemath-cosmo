# Excel Office.js add-in

The [Excel guide](../docs/excel.md) describes installation, formulas and units.
The add-in uses stateless worksheet functions over the WebAssembly wrapper.
Cosmology inputs are numeric ranges, so Excel can track their dependencies.

`COSMO.SET_PARAMS(key, use_radiation)` returns a flat Lambda cosmology range
accepted by the distance and time formulas. Zero omits radiation; a nonzero
integer uses the named set's temperature and neutrino count when both exist.
The dark energy density is derived by the loaded module, including radiation.
`COSMO.COSMOLOGY_SET(key)` returns the eleven nominal catalog values instead.
It does not return the asymmetric errors of the C catalog record.

The worksheet API cannot pass opaque mutable settings handles as cell values.
Use explicit cosmology ranges and relation keys for calculations. Settings
mutation would also need lifecycle and dependency tracking beyond this API.
The WebAssembly worksheet ABI does not export catalog enumeration or settings
key metadata. The per-function reasons are in
[language coverage](../docs/language-coverage.md).

Tests in `tests/language-gaps.test.ts` check those dispositions and replay
named-set model conversion with radiation enabled and disabled.
