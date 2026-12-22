# COSMO, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md <<cut 1485 chars by kit>>

`ricemath-cosmo` is a library that does the maths of the expanding universe. You give it a model of the universe and the redshift of a far object. It tells you how far away the object is, how old its light is and how big it looks. Astronome <<cut 339 chars by kit>>

This page is for Excel. The functions have the prefix `COSMO.`. Type them in a cell, for example `=COSMO.AGE(A1:C1, 1)`. This page lists every function. The page for the [XLL add-in](https://github.com/ricemath/ricemath-cosmo/blob/main/docs <<cut 76 chars by kit>>

## Install

Two add-ins give the same functions. Load only one of them.

- **Office add-in (Office.js):** use it on Excel for the web, Mac or Windows. It runs the WebAssembly build of the library. The steps are below.
- **XLL add-in:** use it on 64-bit Excel for Windows only, when you want a native add-in with no web server. It is not signed. The install steps are on the [XLL page](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel-xll.md).

**Which one:** on Mac or Excel for the web, choose the Office add-in. On Windows desktop Excel with no web server, choose the XLL.

Neither add-in is in a store or a registry. You build the Office add-in from a checkout of this repository. You need Node 22 or newer, the Rust toolchain, and an Excel that supports custom functions with a shared runtime. There is no import <<cut 75 chars by kit>>

These are owner steps from the repository root, requiring Excel with custom functions and shared
runtime support. The gate does not sideload or start a server.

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

   The build compiles the runtime and copies the wrapper, page, metadata, manifest
   and staged wasm, preserving repository-relative paths.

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
   The offline gate omits it. Check loading, help, spills and error messages in Excel.

## Quick start

Set the cells `A1:C1` to `70, 0.3, 0.7`. These are the Hubble constant in km/s/Mpc, the matter share and the dark energy share. Type a formula in another cell. The next block shows each formula and the value that Excel shows. The last two l <<cut 128 chars by kit>>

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

To run this block without Excel, use the program in "Example source" under Technical notes.

## Functions

Every function first takes a horizontal range `c` of finite numeric cells in this order:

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

For a flat model, `ode0` is derived from matter and radiation and must be nonnegative; its input
cell is ignored. Curvature is derived for a curved model. Radiation uses photons and massless
neutrinos; zero temperature means no radiation. `A1:C1 = 70, 0.3, 0.7` selects a curved Lambda model
without radiation, with zero curvature. To explicitly select flat, supply all nine cells with
`kind=0`.

Words used on this page:

- **Redshift (`z`)**: A number that tells how much the light of an object is stretched. A larger redshift means a farther and older object.
- **Cosmology model**: The set of numbers that describes the universe: its expansion rate, what it holds and how space bends.
- **Hubble constant (`h0`)**: The expansion rate of the universe today, in km/s for each Mpc of distance.
- **Mpc**: A megaparsec. It is a length of about 3.26 million light-years.
- **Gyr**: A gigayear. It is one billion years.
- **Matter share (`om0`)**: The part of the total density of the universe that is matter.
- **Dark energy**: The unknown thing that makes the expansion faster. The model `Lambda` keeps it constant.
- **`w`**: The ratio of pressure to density of dark energy. It is -1 for a constant dark energy.
- **Flat universe**: A universe where space is not bent. Parallel lines stay parallel.
- **Curvature**: How much space bends. It is above 0 for an open universe and below 0 for a closed universe.
- **Comoving distance**: A distance measured as if the expansion of the universe stopped today.
- **Luminosity distance**: The distance that you get from how bright an object looks.
- **Angular diameter distance**: The distance that you get from how large an object looks.
- **Distance modulus**: The difference between how bright an object looks and how bright it is, in magnitudes.
- **Lookback time**: How long ago the light of an object left it.
- **Cosmic microwave background**: The oldest light of the universe. It comes from all directions.

Each function takes `c`, the model range, first. All results are numbers in double precision, except `COSMO.MODEL`, which spills one row. The table is the index. Each function has its own section below.

| Excel name | Arguments (units and ranges beyond c) | Result | Rust function |
| --- | --- | --- | --- |
| `COSMO.OMEGA_MATTER` | c; `z`: Redshift (dimensionless, finite and at least 0). | Matter density fraction (dimensionless). | `omega_matter` |
| `COSMO.OMEGA_DARK_ENERGY` | c; `z`: Redshift (dimensionless, finite and at least 0). | Dark energy density fraction (dimensionless). | `omega_dark_energy` |
| `COSMO.OMEGA_PHOTON` | c; `z`: Redshift (dimensionless, finite and at least 0). | Photon density fraction (dimensionless). | `omega_photon` |
| `COSMO.OMEGA_NEUTRINO` | c; `z`: Redshift (dimensionless, finite and at least 0). | Neutrino density fraction (dimensionless). | `omega_neutrino` |
| `COSMO.OMEGA_CURVATURE` | c; `z`: Redshift (dimensionless, finite and at least 0). | Dimensionless. | `omega_curvature` |
| `COSMO.CRITICAL_DENSITY` | c; `z`: Redshift (dimensionless, finite and at least 0). | kg/m^3. | `critical_density` |
| `COSMO.DARK_ENERGY_DENSITY_SCALE` | c; `z`: Redshift (dimensionless, finite and at least 0). | Dimensionless. | `dark_energy_density_scale` |
| `COSMO.DARK_ENERGY_W` | c; `z`: Redshift (dimensionless, finite and at least 0). | Dimensionless. | `dark_energy_w` |
| `COSMO.GROWTH_FACTOR` | c; `z`: Redshift (dimensionless, finite and at least 0). | Dimensionless. | `growth_factor` |
| `COSMO.GROWTH_RATE` | c; `z`: Redshift (dimensionless, finite and at least 0). | Dimensionless. | `growth_rate` |
| `COSMO.COMOVING_DISTANCE` | c; `z`: Redshift (dimensionless, finite and at least 0). | Mpc. | `comoving_distance` |
| `COSMO.LUMINOSITY_DISTANCE` | c; `z`: Redshift (dimensionless, finite and at least 0). | Mpc. | `luminosity_distance` |
| `COSMO.ANGULAR_DIAMETER_DISTANCE` | c; `z`: Redshift (dimensionless, finite and at least 0). | Mpc. | `angular_diameter_distance` |
| `COSMO.E_FUNCTION` | c; `z`: Redshift (dimensionless, finite and at least 0). | Dimensionless. | `e_function` |
| `COSMO.INV_E_FUNCTION` | c; `z`: Redshift (dimensionless, finite and at least 0). | Dimensionless. | `inv_e_function` |
| `COSMO.HUBBLE_PARAMETER` | c; `z`: Redshift (dimensionless, finite and at least 0). | km/s/Mpc. | `hubble_parameter` |
| `COSMO.REDSHIFT_AT_COMOVING_DISTANCE` | c; `value`: Distance (Mpc, finite and at least 0). | Dimensionless. | `redshift_at_comoving_distance` |
| `COSMO.REDSHIFT_AT_LUMINOSITY_DISTANCE` | c; `value`: Distance (Mpc, finite and at least 0). | Dimensionless. | `redshift_at_luminosity_distance` |
| `COSMO.REDSHIFT_AT_DISTANCE_MODULUS` | c; `value`: Distance modulus (magnitudes, finite). | Dimensionless. | `redshift_at_distance_modulus` |
| `COSMO.DISTANCE_MODULUS` | c; `z`: Redshift (dimensionless, finite and at least 0). | magnitudes. | `distance_modulus` |
| `COSMO.PROPER_KPC_PER_ARCMIN` | c; `z`: Redshift (dimensionless, finite and at least 0). | kpc per arcminute. | `proper_kpc_per_arcmin` |
| `COSMO.COMOVING_KPC_PER_ARCMIN` | c; `z`: Redshift (dimensionless, finite and at least 0). | kpc per arcminute. | `comoving_kpc_per_arcmin` |
| `COSMO.HUBBLE_TIME` | c | Gyr. | `hubble_time` |
| `COSMO.LOOKBACK_TIME` | c; `z`: Redshift (dimensionless, finite and at least 0). | Gyr. | `lookback_time` |
| `COSMO.AGE` | c; `z`: Redshift (dimensionless, finite and at least 0). | Gyr. | `age` |
| `COSMO.REDSHIFT_AT_LOOKBACK_TIME` | c; `value`: Lookback time (Gyr, finite, at least 0 and below the age today). | Dimensionless. | `redshift_at_lookback_time` |
| `COSMO.REDSHIFT_AT_AGE` | c; `value`: Age (Gyr, finite, positive and at most the age today). | Dimensionless. | `redshift_at_age` |
| `COSMO.HUBBLE_DISTANCE` | c | Mpc. | `hubble_distance` |
| `COSMO.TRANSVERSE_COMOVING_DISTANCE` | c; `z`: Redshift (dimensionless, finite and at least 0). | Mpc. | `transverse_comoving_distance` |
| `COSMO.COMOVING_DISTANCE_BETWEEN` | c; `z1`: Near redshift (dimensionless, finite and at least 0).; `z2`: Far redshift (dimensionless, finite and at least z1). | Mpc. | `comoving_distance_between` |
| `COSMO.ANGULAR_DIAMETER_DISTANCE_BETWEEN` | c; `z1`: Near redshift (dimensionless, finite and at least 0).; `z2`: Far redshift (dimensionless, finite and at least z1). | Mpc. | `angular_diameter_distance_between` |
| `COSMO.PARTICLE_HORIZON` | c; `z`: Redshift (dimensionless, finite and at least 0). | Mpc. | `particle_horizon` |
| `COSMO.SOUND_HORIZON` | c; `ob0`: Baryon density fraction (dimensionless, finite, 0 through om0).; `z`: Redshift (dimensionless, finite and at least 0). | Mpc. | `sound_horizon` |
| `COSMO.COMOVING_VOLUME` | c; `z`: Redshift (dimensionless, finite and at least 0). | Mpc^3. | `comoving_volume` |
| `COSMO.COMOVING_VOLUME_BETWEEN` | c; `z1`: Near redshift (dimensionless, finite and at least 0).; `z2`: Far redshift (dimensionless, finite and at least z1). | Mpc^3. | `comoving_volume_between` |
| `COSMO.DIFFERENTIAL_COMOVING_VOLUME` | c; `z`: Redshift (dimensionless, finite and at least 0). | Mpc^3 per unit redshift per steradian. | `differential_comoving_volume` |
| `COSMO.MO
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 55144 bytes)
