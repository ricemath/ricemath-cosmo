# RiceMath Cosmo XLL

The native add-in targets 64-bit Excel on Windows. See [the XLL guide](../docs/excel-xll.md)
for installation, numeric model ranges, build instructions, and the full function list.

The catalogue functions use ordinary worksheet values:

| Worksheet function | Input | Output |
| --- | --- | --- |
| `COSMO.SET_COUNT()` | none | Number of named cosmology sets |
| `COSMO.SET_KEY(index)` | Zero-based integer index | Set key text |
| `COSMO.SET_PARAMS(key,use_radiation)` | Set key text; radiation 0 or 1 | Nine-cell model row accepted by the distance, time, and halo functions |
| `COSMO.SETTINGS_INFO_COUNT()` | none | Number of settings metadata rows |
| `COSMO.SETTINGS_INFO(index)` | Zero-based integer index | Eleven-cell metadata row |
| `COSMO.VERSION()` | none | C library version text |

`SET_PARAMS` returns H0, Om0, Ode0, Tcmb0, Neff, dark energy code, w0, wa, kind,
in the same order as the input model range. `use_radiation=1` uses the set's
radiation parameters when available; 0 omits radiation.

`SETTINGS_INFO` returns key, unit, default name, citation, locator, explanation,
has-default flag, default numeric value, minimum, maximum, and minimum-open flag.
Nonfinite numeric metadata gives `#NUM!` in that cell. All text fields fit the
XLL's 255-character text storage. Invalid, fractional, negative, or nonfinite
indexes give `#NUM!`, as do indexes at or above the corresponding count.

For example, `=COSMO.SET_KEY(0)` gives the key of the first named set. Pass that
cell to `=COSMO.SET_PARAMS(A1,1)` and use its spilled row as a model range.

The C settings API requires a caller-owned, aligned opaque memory block and
mutates that block. Worksheet values have no ownership or lifetime for that
object, and this add-in exposes no settings object handles. Functions that need
such an object are accounted for individually in
[language coverage](../docs/language-coverage.md). Metadata queries need no settings
object and are exposed above. The ordinary numerical functions take explicit
model ranges and other numerical inputs.

`tests/catalog.h`, included by `tests/harness.c`, checks registration and guide
coverage, compares every named set (with and without radiation) and every
metadata row against the C API, checks version text, and exercises invalid
inputs. It also passes each returned model row to the distance UDF. Existing
fixture replay and `tests/data/` checks run in the same harness. No repository
file is read by the installed XLL during worksheet calculation.
