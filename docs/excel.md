# Excel Office.js add-in

## Status

The Office.js add-in, generated metadata, shared runtime, build, and Node checks
are implemented. Nothing is published: no AppSource listing or npm release.
The native Excel XLL chain follows this Office.js chain and is a separate binding.
The owner performs publication and checks the add-in in Excel.

## Functions

The namespace is `COSMO`. Every computation uses double precision (`f64`) only.
These functions return numbers, except `MODEL`, which spills one row.

Every function takes `c`, a horizontal cosmology range, first. Cells are read in
this order; all numeric inputs must be finite:

| Cell | Meaning | Unit and range | Default when omitted |
| --- | --- | --- | --- |
| 1 | `h0` | km/s/Mpc, greater than 0 | 0, which is invalid |
| 2 | `om0` | matter density fraction, at least 0 | 0 |
| 3 | `ode0` | dark energy density fraction, at least 0 for curved models | 0 |
| 4 | `tCmb0` | microwave background temperature, K, at least 0 | 0 |
| 5 | `nEff` | effective massless neutrino count, at least 0 | 0 |
| 6 | `dark` | 0: Lambda; 1: constant w; 2: w0wa | 0 |
| 7 | `w0` | dimensionless equation of state; used as w for `dark=1` | 0 |
| 8 | `wa` | dimensionless equation of state evolution, for `dark=2` | 0 |
| 9 | `kind` | 0: flat; 1: curved | 1 |

For a flat model, `ode0` is derived from matter and radiation and must be
nonnegative; its input cell is ignored. Curvature is derived for a curved model.
Radiation uses photons and massless neutrinos; zero temperature means no radiation.
For example, `A1:C1 = 70, 0.3, 0.7` selects a curved Lambda model without radiation,
whose curvature is zero for these parameters. To explicitly select flat, supply
all nine cells with `kind=0`.

In the table, `c` means the range above, `z` is dimensionless, finite and at least
0, and `z1,z2` are finite redshifts with `0 <= z1 <= z2`. A `value` is finite and
has the unit and bounds stated in its row. All Rust names refer to functions in
`ricemath_cosmo`, except `MODEL`, which calls the model constructors and getters.

| Excel name | Arguments (units and ranges beyond c) | Result | Rust function |
| --- | --- | --- | --- |
| `COSMO.OMEGA_MATTER` | c; `z`: Redshift (dimensionless, finite and at least 0). | Matter density fraction (dimensionless). | `density::omega_matter` |
| `COSMO.OMEGA_DARK_ENERGY` | c; `z`: Redshift (dimensionless, finite and at least 0). | Dark energy density fraction (dimensionless). | `density::omega_dark_energy` |
| `COSMO.OMEGA_PHOTON` | c; `z`: Redshift (dimensionless, finite and at least 0). | Photon density fraction (dimensionless). | `density::omega_photon` |
| `COSMO.OMEGA_NEUTRINO` | c; `z`: Redshift (dimensionless, finite and at least 0). | Neutrino density fraction (dimensionless). | `density::omega_neutrino` |
| `COSMO.OMEGA_CURVATURE` | c; `z`: Redshift (dimensionless, finite and at least 0). | Dimensionless. | `density::omega_curvature` |
| `COSMO.CRITICAL_DENSITY` | c; `z`: Redshift (dimensionless, finite and at least 0). | kg/m^3. | `density::critical_density` |
| `COSMO.DARK_ENERGY_DENSITY_SCALE` | c; `z`: Redshift (dimensionless, finite and at least 0). | Dimensionless. | `density::dark_energy_density_scale` |
| `COSMO.DARK_ENERGY_W` | c; `z`: Redshift (dimensionless, finite and at least 0). | Dimensionless. | `density::dark_energy_w` |
| `COSMO.GROWTH_FACTOR` | c; `z`: Redshift (dimensionless, finite and at least 0). | Dimensionless. | `growth::growth_factor` |
| `COSMO.GROWTH_RATE` | c; `z`: Redshift (dimensionless, finite and at least 0). | Dimensionless. | `growth::growth_rate` |
| `COSMO.COMOVING_DISTANCE` | c; `z`: Redshift (dimensionless, finite and at least 0). | Mpc. | `distance::comoving_distance` |
| `COSMO.LUMINOSITY_DISTANCE` | c; `z`: Redshift (dimensionless, finite and at least 0). | Mpc. | `distance::luminosity_distance` |
| `COSMO.ANGULAR_DIAMETER_DISTANCE` | c; `z`: Redshift (dimensionless, finite and at least 0). | Mpc. | `distance::angular_diameter_distance` |
| `COSMO.E_FUNCTION` | c; `z`: Redshift (dimensionless, finite and at least 0). | Dimensionless. | `hubble::e_function` |
| `COSMO.INV_E_FUNCTION` | c; `z`: Redshift (dimensionless, finite and at least 0). | Dimensionless. | `hubble::inv_e_function` |
| `COSMO.HUBBLE_PARAMETER` | c; `z`: Redshift (dimensionless, finite and at least 0). | km/s/Mpc. | `hubble::hubble_parameter` |
| `COSMO.REDSHIFT_AT_COMOVING_DISTANCE` | c; `value`: Distance (Mpc, finite and at least 0). | Dimensionless. | `inverse::redshift_at_comoving_distance` |
| `COSMO.REDSHIFT_AT_LUMINOSITY_DISTANCE` | c; `value`: Distance (Mpc, finite and at least 0). | Dimensionless. | `inverse::redshift_at_luminosity_distance` |
| `COSMO.REDSHIFT_AT_DISTANCE_MODULUS` | c; `value`: Distance modulus (magnitudes, finite). | Dimensionless. | `inverse::redshift_at_distance_modulus` |
| `COSMO.DISTANCE_MODULUS` | c; `z`: Redshift (dimensionless, finite and at least 0). | magnitudes. | `scale::distance_modulus` |
| `COSMO.PROPER_KPC_PER_ARCMIN` | c; `z`: Redshift (dimensionless, finite and at least 0). | kpc per arcminute. | `scale::proper_kpc_per_arcmin` |
| `COSMO.COMOVING_KPC_PER_ARCMIN` | c; `z`: Redshift (dimensionless, finite and at least 0). | kpc per arcminute. | `scale::comoving_kpc_per_arcmin` |
| `COSMO.HUBBLE_TIME` | c | Gyr. | `time::hubble_time` |
| `COSMO.LOOKBACK_TIME` | c; `z`: Redshift (dimensionless, finite and at least 0). | Gyr. | `time::lookback_time` |
| `COSMO.AGE` | c; `z`: Redshift (dimensionless, finite and at least 0). | Gyr. | `time::age` |
| `COSMO.REDSHIFT_AT_LOOKBACK_TIME` | c; `value`: Lookback time (Gyr, finite, at least 0 and below the age today). | Dimensionless. | `inverse_time::redshift_at_lookback_time` |
| `COSMO.REDSHIFT_AT_AGE` | c; `value`: Age (Gyr, finite, positive and at most the age today). | Dimensionless. | `inverse_time::redshift_at_age` |
| `COSMO.HUBBLE_DISTANCE` | c | Mpc. | `transverse::hubble_distance` |
| `COSMO.TRANSVERSE_COMOVING_DISTANCE` | c; `z`: Redshift (dimensionless, finite and at least 0). | Mpc. | `transverse::transverse_comoving_distance` |
| `COSMO.COMOVING_DISTANCE_BETWEEN` | c; `z1`: Near redshift (dimensionless, finite and at least 0).; `z2`: Far redshift (dimensionless, finite and at least z1). | Mpc. | `transverse::comoving_distance_between` |
| `COSMO.ANGULAR_DIAMETER_DISTANCE_BETWEEN` | c; `z1`: Near redshift (dimensionless, finite and at least 0).; `z2`: Far redshift (dimensionless, finite and at least z1). | Mpc. | `transverse::angular_diameter_distance_between` |
| `COSMO.PARTICLE_HORIZON` | c; `z`: Redshift (dimensionless, finite and at least 0). | Mpc. | `horizon::particle_horizon` |
| `COSMO.SOUND_HORIZON` | c; `ob0`: Baryon density fraction (dimensionless, finite, 0 through om0).; `z`: Redshift (dimensionless, finite and at least 0). | Mpc. | `sound_horizon::sound_horizon` |
| `COSMO.COMOVING_VOLUME` | c; `z`: Redshift (dimensionless, finite and at least 0). | Mpc^3. | `volume::comoving_volume` |
| `COSMO.COMOVING_VOLUME_BETWEEN` | c; `z1`: Near redshift (dimensionless, finite and at least 0).; `z2`: Far redshift (dimensionless, finite and at least z1). | Mpc^3. | `volume_between::comoving_volume_between` |
| `COSMO.DIFFERENTIAL_COMOVING_VOLUME` | c; `z`: Redshift (dimensionless, finite and at least 0). | Mpc^3 per unit redshift per steradian. | `volume::differential_comoving_volume` |
| `COSMO.MODEL` | c | One row: h0 (km/s/Mpc), om0, ode0, ogamma0, onu0, or0, ok0 (dimensionless), flat (TRUE/FALSE). | `Cosmology::flat` / `Cosmology::new`, getters |

`GROWTH_FACTOR` and `GROWTH_RATE` require Lambda dark energy, no radiation and
positive matter density. `SOUND_HORIZON` requires photons (`tCmb0 > 0`) and
`0 <= ob0 <= om0`. `DISTANCE_MODULUS` has no finite value at `z=0`.
Inverse functions search through `z=1e12`; a target must lie in the attainable
range. Inverse luminosity distance and distance modulus use the rising branch;
closed models whose luminosity distance does not rise up to the answer are
outside their contract. `MODEL` returns `h0, om0, ode0, ogamma0, onu0, or0, ok0,
flat`, with a Boolean in the final cell. Keep the spill cells empty.

## Errors

| Failure | Excel cell | Hover message |
| --- | --- | --- |
| Invalid input (`INVALID_INPUT`) | `#NUM!` | Input name, when present, followed by the core reason |
| No finite value (`NO_VALUE`) | `#NUM!` | Core reason, with input name when present |
| Solver or integration failure (`NO_CONVERGENCE`) | `#VALUE!` | Core reason |
| Other `CosmoError` statuses, including bad calls | `#VALUE!` | Error reason |

Select or hover over an error cell to inspect its message. For example, an
invalid redshift names `z`, and a distance modulus at zero explains that the
luminosity distance is not greater than zero. The runtime creates a
`CustomFunctions.Error` with that code and message. `#N/A` is available to the
error factory but no current core status maps to it. Exceptions other than
`CosmoError`, including WebAssembly traps or a runtime that has not loaded,
pass through; they do not receive this mapping.

## How it works

The manifest selects namespace `COSMO` and the long-lived shared runtime page
`excel/src/functions.html`. That page loads Office.js and `register.js`.
After `Office.onReady`, the runtime fetches the wasm module, calls `setEngine`,
installs the Excel error factory, and associates every ID with its TypeScript
function. `excel/generated/functions.json` is generated from the JSDoc in
`excel/src/`; it supplies Excel's names, argument help and result shapes.
The gate checks that it matches the source. Do not edit it by hand.

Each function reads the cosmology range and calls the JavaScript wrapper's `f64`
member. The Rust wasm dispatcher constructs and validates the model and calls
the core calculation; TypeScript computes no cosmological values. The core
transcendental operations use `libm`. There are no runtime npm dependencies.
See [the wasm document](wasm.md) for the ABI, wrapper and module build.

## Build and sideload

These are owner steps, run from the repository root. They require an Excel host
with custom functions and shared runtime support; the gate does not sideload
or start a server.

1. Install the wasm target if needed, then build and stage the module:

   ```sh
   rustup target add wasm32-unknown-unknown
   cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-cosmo-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_cosmo_wasm.wasm target/wasm/ricemath_cosmo_wasm.wasm
   ```

2. Put the host TypeScript tools on `PATH` (see below) and build:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

   The build preserves repository-relative paths, compiles the runtime, and
   copies the wrapper, page, metadata and manifest. It copies the staged wasm
   beside `register.js`; ensure the staged module exists before sideloading.

3. Serve `target/excel/dist` over HTTPS on `localhost:3000` using an owner-managed
   server and a locally trusted certificate. The manifest URLs are placeholders
   for sideloading, not a deployed service. For example, the page must resolve at
   `https://localhost:3000/excel/src/functions.html` and the metadata at
   `https://localhost:3000/excel/generated/functions.json`.
4. In Excel, use **Insert > Add-ins > Upload My Add-in** and choose
   `target/excel/dist/excel/manifest.xml`. Enter the model cells and a formula
   from the example below. Menu availability depends on the host and policy.
5. The online `office-addin-manifest validate` command, with
   `target/excel/dist/excel/manifest.xml` as its argument, is an owner check.
   It is not run by the offline gate. Check actual loading, help, spill behavior,
   and error hover messages in Excel before distributing the add-in.

## Lint and tests

Install host tools separately as an owner step; the gate never runs npm install:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select another tool prefix. `tools/gate.sh` uses that
prefix, defaulting to the path above. Run the gate with `nice -n 10 tools/gate.sh`.
Its Excel steps check:

- `functions-json --check`: generated metadata agrees with JSDoc.
- Strict TypeScript checking of the runtime and Node tests, including erasable syntax.
- ESLint with strict type-aware rules, warnings as errors, and Prettier over `excel/`.
- `check-manifest`: XML structure, namespace, resources and placeholder URLs.
- Every `excel/tests/*.test.ts` under Node, over the built wasm module: dispatch,
  native result replay with equal bits, errors, registration, build and this document.
- The add-in build into `target/excel/dist`.

Missing host tools or wasm artifacts produce `SKIPPED:` messages; they do not
prove those checks passed. No Excel installation is needed for the Node tests.
A lint exception uses only `// eslint-disable-next-line <rule> -- <reason>`.

To run just the documentation tests after staging the module:

```sh
RICEMATH_COSMO_WASM="$PWD/target/wasm/ricemath_cosmo_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

`docs.test.ts` checks the example output line by line, reports the document line
on a mismatch, checks its own changed-output cases, compares the source block
verbatim, and checks every generated function ID and the required sections.
Each new documentation test has a 10-second child-process timeout and runs in
under a minute.

## Example

Set `A1:C1` to `70, 0.3, 0.7`. Numeric cells below use 12 significant digits;
Excel's display format may show fewer. The columns combine the cell's error code
with its hover message. The final formula uses the smallest positive double
(`5E-324`) to exercise the inverse solver's convergence error; it is an edge case,
not a practical distance measurement. The other results have the units listed
in the function table.

Run the source with Node 22's TypeScript stripping:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_cosmo_wasm.wasm
```

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Cell value / hover message
=COSMO.E_FUNCTION(A1:C1,1) | 1.76068168617
=COSMO.OMEGA_MATTER(A1:C1,1) | 0.774193548387
=COSMO.COMOVING_DISTANCE(A1:C1,1) | 3303.82880589
=COSMO.AGE(A1:C1,1) | 5.75164694345
=COSMO.COMOVING_VOLUME(A1:C1,1) | 151057125321
=COSMO.DISTANCE_MODULUS(A1:C1,0) | #NUM! the luminosity distance is not greater than 0
=COSMO.REDSHIFT_AT_COMOVING_DISTANCE(A1:C1,5E-324) | #VALUE! the inverse solver reached 200 refinement steps
```

```ts
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/cosmo.js";
import { setEngine } from "../src/engine.ts";
import {
  age,
  comoving_distance,
  comoving_volume,
  distance_modulus,
  e_function,
  omega_matter,
  redshift_at_comoving_distance,
} from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("usage: example.ts <module.wasm>");
setEngine(await load(readFileSync(path)));
const c = [[70, 0.3, 0.7]];
const rows: [string, () => number][] = [
  ["=COSMO.E_FUNCTION(A1:C1,1)", (): number => e_function(c, 1)],
  ["=COSMO.OMEGA_MATTER(A1:C1,1)", (): number => omega_matter(c, 1)],
  ["=COSMO.COMOVING_DISTANCE(A1:C1,1)", (): number => comoving_distance(c, 1)],
  ["=COSMO.AGE(A1:C1,1)", (): number => age(c, 1)],
  ["=COSMO.COMOVING_VOLUME(A1:C1,1)", (): number => comoving_volume(c, 1)],
  ["=COSMO.DISTANCE_MODULUS(A1:C1,0)", (): number => distance_modulus(c, 0)],
  [
    "=COSMO.REDSHIFT_AT_COMOVING_DISTANCE(A1:C1,5E-324)",
    (): number => redshift_at_comoving_distance(c, Number.MIN_VALUE),
  ],
];
console.log("Formula | Cell value / hover message");
for (const [formula, evaluate] of rows) {
  let cell: string;
  try {
    cell = evaluate().toPrecision(12);
  } catch (error) {
    if (!(error instanceof Error) || !/^#(?:NUM!|VALUE!)/u.test(error.message)) throw error;
    cell = error.message;
  }
  console.log(`${formula} | ${cell}`);
}
```
