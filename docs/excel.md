# COSMO, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cosmo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-cosmo/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-cosmo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cosmo/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cosmo/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cosmo/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cosmo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cosmo/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cosmo/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cosmo/blob/main/vb/README.md)

`ricemath-cosmo` is a library that does the maths of the expanding universe. You give it a model of the universe and the redshift of a far object. It tells you how far away the object is, how old its light is and how big it looks. Astronomers use it to plan sky surveys and to read their measurements. Students use it to learn how the universe grows. For example, a galaxy has a redshift of 1. The library tells you that its luminosity distance is about 6600 Mpc for a flat model with a Hubble constant of 70 and a matter share of 0.3. The answers are the same on every computer.

This page is for Excel. The functions have the prefix `COSMO.`. Type them in a cell, for example `=COSMO.AGE(A1:C1, 1)`. This page lists every function. The page for the [XLL add-in](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel-xll.md) has the install steps and technical text of the native route.

## Install

Two add-ins give the same functions. Load only one of them.

- **Office add-in (Office.js):** use it on Excel for the web, Mac or Windows. It runs the WebAssembly build of the library. The steps are below.
- **XLL add-in:** use it on 64-bit Excel for Windows only, when you want a native add-in with no web server. It is not signed. The install steps are on the [XLL page](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel-xll.md).

**Which one:** on Mac or Excel for the web, choose the Office add-in. On Windows desktop Excel with no web server, choose the XLL.

Neither add-in is in a store or a registry. You build the Office add-in from a checkout of this repository. You need Node 22 or newer, the Rust toolchain, and an Excel that supports custom functions with a shared runtime. There is no import line: after the add-in loads, every `COSMO.` function works in every cell.

Do these steps by hand on your computer, from the repository root. They need Excel with custom functions and shared
runtime support.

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

3. Serve `target/excel/dist` over HTTPS on `localhost:3000` using a server
   that you manage and a locally trusted certificate. The manifest URLs are placeholders
   for sideloading, not a deployed service. For example, the page must resolve at
   `https://localhost:3000/excel/src/functions.html` and the metadata at
   `https://localhost:3000/excel/generated/functions.json`.
4. In Excel, use **Insert > Add-ins > Upload My Add-in** and choose
   `target/excel/dist/excel/manifest.xml`. Enter the model cells and a formula
   from the example below. Menu availability depends on the host and policy.
5. The online `office-addin-manifest validate` command, with
   `target/excel/dist/excel/manifest.xml` as its argument, is a check that you can run.
   Check loading, help, spills and error messages in Excel.

## Quick start

Set the cells `A1:C1` to `70, 0.3, 0.7`. These are the Hubble constant in km/s/Mpc, the matter share and the dark energy share. Type a formula in another cell. The next block shows each formula and the value that Excel shows. The last two lines show errors with their hover messages. The last formula uses the smallest positive double, `5E-324`, to make a solver fail.

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Cell value / hover message
=COSMO.E_FUNCTION(A1:C1,1) | 1.76068168617
=COSMO.OMEGA_MATTER(A1:C1,1) | 0.774193548387
=COSMO.COMOVING_DISTANCE(A1:C1,1) | 3303.82880589
=COSMO.AGE(A1:C1,1) | 5.75164694345
=COSMO.COMOVING_VOLUME(A1:C1,1) | 151057125321
=COSMO.DISTANCE_MODULUS(A1:C1,0) | #NUM! the luminosity distance is not greater than 0
=COSMO.HALO_RADIUS_KPC(A1:C1,1,1E12,200) | 141.471113444
=COSMO.NFW_CIRCULAR_VELOCITY_KM_S(1E12,200,5,50) | 151.392764473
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
| `COSMO.VIRIAL_OVERDENSITY_BN98` | c; `z`: Redshift (dimensionless, finite and at least 0). | Virial overdensity of a halo in the Bryan and Norman 1998 fit. | `virial_overdensity_bn98` |
| `COSMO.HALO_RADIUS_KPC` | c; `z`: Redshift (dimensionless, finite and at least 0).; `mass_msun`: Halo mass in solar masses (positive).; `overdensity`: Overdensity relative to the critical density (positive). | Halo radius for a mass and an overdensity. | `halo_radius_kpc` |
| `COSMO.HALO_MASS_MSUN` | c; `z`: Redshift (dimensionless, finite and at least 0).; `radius_kpc`: Halo radius in kpc (positive).; `overdensity`: Overdensity relative to the critical density (positive). | Halo mass for a radius and an overdensity. | `halo_mass_msun` |
| `COSMO.NFW_DENSITY_MSUN_KPC3` | `mass_msun`: Halo mass in solar masses (positive).; `radius_kpc`: Halo radius in kpc (positive).; `concentration`: NFW concentration (positive).; `r_kpc`: Radius of the point in kpc (positive). | NFW density at a radius. | `nfw_density_msun_kpc3` |
| `COSMO.NFW_ENCLOSED_MASS_MSUN` | `mass_msun`: Halo mass in solar masses (positive).; `radius_kpc`: Halo radius in kpc (positive).; `concentration`: NFW concentration (positive).; `r_kpc`: Radius of the point in kpc (nonnegative). | NFW mass inside a radius. | `nfw_enclosed_mass_msun` |
| `COSMO.NFW_CIRCULAR_VELOCITY_KM_S` | `mass_msun`: Halo mass in solar masses (positive).; `radius_kpc`: Halo radius in kpc (positive).; `concentration`: NFW concentration (positive).; `r_kpc`: Radius of the point in kpc (positive). | NFW circular velocity at a radius. | `nfw_circular_velocity_km_s` |
| `COSMO.NFW_POTENTIAL_KM2_S2` | `mass_msun`: Halo mass in solar masses (positive).; `radius_kpc`: Halo radius in kpc (positive).; `concentration`: NFW concentration (positive).; `r_kpc`: Radius of the point in kpc (positive). | NFW potential at a radius. | `nfw_potential_km2_s2` |
| `COSMO.NFW_CONVERT_CONCENTRATION` | `concentration`: NFW concentration at the first overdensity (positive).; `overdensity_from`: First overdensity relative to the critical density (positive).; `overdensity_to`: Second overdensity relative to the critical density (positive). | NFW concentration for another overdensity. | `nfw_convert_concentration` |
| `COSMO.HALO_CONCENTRATION` | `key`: Relation name: duffy2008_200c_full_z0_2, duttonmaccio2014_nfw_200c or duttonmaccio2014_nfw_vir.; `mass_msun_per_h`: Halo mass in solar masses per h (positive).; `z`: Redshift (dimensionless, finite and at least 0). | Halo concentration from a named relation. | `halo_concentration` |
| `COSMO.HALO_MULTIPLICITY` | `key`: Set name: tinker2008_table2_delta200.; `sigma`: Mass variance sigma (positive).; `z`: Redshift (dimensionless, finite and at least 0). | Halo multiplicity function f(sigma) from a named set. | `halo_multiplicity` |
| `COSMO.SET_PARAMS` | `key`: Named cosmological parameter set; `use_radiation`: zero omits radiation, a nonzero integer uses it when available. | Flat Lambda cosmology range for distance and time functions. | `set_params` |
| `COSMO.COSMOLOGY_SET` | `key`: Set name: planck2018_ttteee_lowe_lensing, planck2018_ttteee_lowe_lensing_bao, planck2015_ttteee_lowp_lensing_ext or wmap9_ecmb_bao_h0. | Values of a named cosmological parameter set. | `cosmology_set` |
| `COSMO.PROPER_KPC_PER_ARCSEC` | c; `z`: Redshift (dimensionless, finite and at least 0). | Proper size in kpc of one arcsecond at redshift z. | `proper_kpc_per_arcsec` |
| `COSMO.LOOKBACK_TIME_BETWEEN` | c; `z1`: First redshift (dimensionless, finite and at least 0).; `z2`: Second redshift (dimensionless, finite and at least 0). | Time between two redshifts. | `lookback_time_between` |
| `COSMO.SURVEY_COMOVING_VOLUME` | c; `z_low`: Lower redshift (dimensionless, finite and at least 0).; `z_high`: Upper redshift (dimensionless, finite and at least z_low).; `area_deg2`: Sky area in square degrees (positive). | Comoving volume of a survey between two redshifts. | `survey_comoving_volume` |
| `COSMO.LUMINOSITY_ERG_S` | c; `z`: Redshift (dimensionless, finite and greater than 0).; `flux_erg_s_cm2`: Flux in erg/s/cm^2 (nonnegative). | Luminosity from a flux at redshift z. | `luminosity_erg_s` |
| `COSMO.FLUX_ERG_S_CM2` | c; `z`: Redshift (dimensionless, finite and greater than 0).; `luminosity_erg_s`: Luminosity in erg/s (nonnegative). | Flux from a luminosity at redshift z. | `flux_erg_s_cm2` |
| `COSMO.BAND_LUMINOSITY_ERG_S` | c; `z`: Redshift (dimensionless, finite and greater than 0).; `flux_erg_s_cm2`: Flux in erg/s/cm^2 (nonnegative).; `photon_index`: Photon index of the power law (finite). | Luminosity in the rest-frame band from a flux, with a K correction for a power law. | `band_luminosity_erg_s` |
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
| `COSMO.TRANSFER_EH98` | `k`: Wavenumber in h/Mpc (finite, positive).; `omega_m`; `omega_b`; `h`; `t_cmb`: CMB temperature in K. | Transfer function (dimensionless). | `transfer_eh98` |
| `COSMO.TRANSFER_EH98_NOWIGGLE` | same as `COSMO.TRANSFER_EH98` | Transfer function without wiggles (dimensionless). | `transfer_eh98_nowiggle` |
| `COSMO.RECOMBINATION_REDSHIFT_HS96` | `baryon_h2`; `matter_h2` | Redshift (dimensionless). | `recombination_redshift_hs96` |
| `COSMO.DRAG_REDSHIFT_EH98` | `baryon_h2`; `matter_h2` | Redshift (dimensionless). | `drag_redshift_eh98` |
| `COSMO.POWER_SPECTRUM_EH98` | c; `k`; `z`; `n_s`; `amplitude`; `omega_b`; `t_cmb` | Mpc^3 per h^3. | `power_spectrum_eh98` |
| `COSMO.SIGMA8_FROM_AMPLITUDE` | c; `n_s`; `amplitude`; `omega_b`; `t_cmb` | sigma8 (dimensionless). | `sigma8_from_amplitude` |
| `COSMO.AMPLITUDE_FROM_SIGMA8` | c; `n_s`; `sigma8`; `omega_b`; `t_cmb` | Amplitude in (Mpc/h)^(3+n_s). | `amplitude_from_sigma8` |
| `COSMO.MODEL` | c | One row: h0 (km/s/Mpc), om0, ode0, ogamma0, onu0, or0, ok0 (dimensionless), flat (TRUE/FALSE). | `Cosmology::flat` / `Cosmology::new`, getters |

`GROWTH_FACTOR` and `GROWTH_RATE` require Lambda dark energy, no radiation and positive matter
density. `TRANSFER_EH98`, `TRANSFER_EH98_NOWIGGLE`, `RECOMBINATION_REDSHIFT_HS96` and `DRAG_REDSHIFT_EH98` take no model range. The three power functions need Lambda dark energy and no radiation. `SOUND_HORIZON` requires photons (`tCmb0 > 0`) and `0 <= ob0 <= om0`. `DISTANCE_MODULUS`
has no finite value at `z=0`. Inverse functions search through `z=1e12`; a target must lie in the
attainable range. Inverse luminosity distance and distance modulus use the rising branch; closed
models whose luminosity distance does not rise up to the answer are outside their contract. `MODEL`
returns `h0, om0, ode0, ogamma0, onu0, or0, ok0, flat`, with a Boolean in the final cell. Keep the
spill cells empty.

### `COSMO.MODEL`

- **In plain words:** Checks a model and tells you its derived density shares. Use it to see what the library computes from your numbers.
- **Call:** `=COSMO.MODEL(A1:C1)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |

- **Result:** One row of 8 cells (a spill): `h0` (km/s/Mpc), `om0`, `ode0`, `ogamma0`, `onu0`, `or0`, `ok0` (no unit) and `flat` (TRUE or FALSE). Keep the cells to the right empty.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: A model field is outside its range. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.MODEL(A1:C1) | 70, 0.3, 0.7, 0, 0, 0, 0, FALSE
```

- **Method:** It checks each input and derives the density shares.

### `COSMO.E_FUNCTION`

- **In plain words:** Tells you how fast the universe expands at a redshift, compared with now. Use it when you need the expansion rate as a plain ratio.
- **Call:** `=COSMO.E_FUNCTION(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: dimensionless. A number with no unit. It is 1 at redshift 0 and grows with `z`.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.E_FUNCTION(A1:C1,1) | 1.76068168617
```

- **Method:** It adds the matter, radiation, curvature and dark energy terms and takes the square root.

### `COSMO.INV_E_FUNCTION`

- **In plain words:** Tells you the inverse of the expansion ratio at a redshift. Use it when you build your own distance or time integral.
- **Call:** `=COSMO.INV_E_FUNCTION(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: dimensionless. A number with no unit. It is 1 at redshift 0 and falls with `z`.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.INV_E_FUNCTION(A1:C1,1) | 0.567961834247
```

- **Method:** It computes one divided by `e_function`.

### `COSMO.HUBBLE_PARAMETER`

- **In plain words:** Tells you how fast space expands at a redshift, in km/s for each Mpc of distance. Use it when you need the real expansion rate, not a ratio.
- **Call:** `=COSMO.HUBBLE_PARAMETER(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: km/s/Mpc. The Hubble parameter in km/s/Mpc.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.HUBBLE_PARAMETER(A1:C1,1) | 123.247718032
```

- **Method:** It multiplies the Hubble constant of the model by `e_function`.

### `COSMO.COMOVING_DISTANCE`

- **In plain words:** Tells you how far away an object is today, along the line of sight, when you know its redshift. Use it for maps of galaxies.
- **Call:** `=COSMO.COMOVING_DISTANCE(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: Mpc. The comoving distance in Mpc.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.COMOVING_DISTANCE(A1:C1,1) | 3303.82880589
```

- **Method:** It integrates the inverse expansion ratio from redshift 0 to `z` with a fixed Gauss rule.

### `COSMO.LUMINOSITY_DISTANCE`

- **In plain words:** Tells you the distance that links how bright an object looks to how bright it really is. Use it for supernovae and other standard candles.
- **Call:** `=COSMO.LUMINOSITY_DISTANCE(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: Mpc. The luminosity distance in Mpc.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.LUMINOSITY_DISTANCE(A1:C1,1) | 6607.65761177
```

- **Method:** It multiplies the transverse comoving distance by one plus `z`.

### `COSMO.ANGULAR_DIAMETER_DISTANCE`

- **In plain words:** Tells you the distance that links the size of an object to the angle it covers in the sky. Use it to find the real size of a galaxy or a cluster.
- **Call:** `=COSMO.ANGULAR_DIAMETER_DISTANCE(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: Mpc. The angular diameter distance in Mpc.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.ANGULAR_DIAMETER_DISTANCE(A1:C1,1) | 1651.91440294
```

- **Method:** It divides the transverse comoving distance by one plus `z`.

### `COSMO.VIRIAL_OVERDENSITY_BN98`

- **In plain words:** Tells you how many times the critical density the mean density inside a just-collapsed halo is, at a redshift. Use it to pick the halo edge.
- **Call:** `=COSMO.VIRIAL_OVERDENSITY_BN98(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. A flat model with a cosmological constant. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: dimensionless, relative to the critical density.
- **Errors:** The cell shows `#NUM!` when an input is out of range. Cause for this function: `z` is not finite or is below 0, or the model is not flat with a cosmological constant. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.VIRIAL_OVERDENSITY_BN98(A1:I1,1) | 157.116368125
```

- **Method:** It applies the fit of Bryan and Norman (1998) to the matter fraction at `z`.

### `COSMO.HALO_RADIUS_KPC`

- **In plain words:** Tells you the radius of a halo of a given mass, in kpc. Use it to size a halo from its mass.
- **Call:** `=COSMO.HALO_RADIUS_KPC(A1:C1,z,mass_msun,overdensity)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. A flat model with a cosmological constant. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |
| `mass_msun` | number | solar masses | Halo mass. | Positive. |
| `overdensity` | number | none | Overdensity relative to the critical density. | Positive. |

- **Result:** A number. Unit: kpc.
- **Errors:** The cell shows `#NUM!` when an input is out of range. Cause for this function: An input is not finite or is out of its limit. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.HALO_RADIUS_KPC(A1:C1,1,1E12,200) | 141.471113444
```

- **Method:** It sets the mean density inside the radius equal to the overdensity times the critical density at `z`.

### `COSMO.HALO_MASS_MSUN`

- **In plain words:** Tells you the mass of a halo of a given radius, in solar masses. Use it to weigh a halo from its size.
- **Call:** `=COSMO.HALO_MASS_MSUN(A1:C1,z,radius_kpc,overdensity)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. A flat model with a cosmological constant. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |
| `radius_kpc` | number | kpc | Halo radius. | Positive. |
| `overdensity` | number | none | Overdensity relative to the critical density. | Positive. |

- **Result:** A number. Unit: solar masses.
- **Errors:** The cell shows `#NUM!` when an input is out of range. Cause for this function: An input is not finite or is out of its limit. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.HALO_MASS_MSUN(A1:C1,0,200,200) | 911433481251
```

- **Method:** It is the inverse of `HALO_RADIUS_KPC`.

### `COSMO.NFW_DENSITY_MSUN_KPC3`

- **In plain words:** Tells you how dense a dark matter halo is at a distance from its centre. Use it for the radial density of an NFW halo.
- **Call:** `=COSMO.NFW_DENSITY_MSUN_KPC3(mass_msun,radius_kpc,concentration,r_kpc)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mass_msun` | number | solar masses | Halo mass. | Positive. |
| `radius_kpc` | number | kpc | Halo radius. | Positive. |
| `concentration` | number | none | NFW concentration. | Positive. |
| `r_kpc` | number | kpc | Radius of the point. | Positive. |

- **Result:** A number. Unit: solar masses per kpc cubed.
- **Errors:** The cell shows `#NUM!` when an input is out of range. Cause for this function: An input is not finite or is out of its limit. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.NFW_DENSITY_MSUN_KPC3(1E12,200,5,50) | 205010.66979
```

- **Method:** It scales the NFW shape so that the mass inside the halo radius is the halo mass.

### `COSMO.NFW_ENCLOSED_MASS_MSUN`

- **In plain words:** Tells you how much mass of an NFW halo lies inside a distance from its centre.
- **Call:** `=COSMO.NFW_ENCLOSED_MASS_MSUN(mass_msun,radius_kpc,concentration,r_kpc)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mass_msun` | number | solar masses | Halo mass. | Positive. |
| `radius_kpc` | number | kpc | Halo radius. | Positive. |
| `concentration` | number | none | NFW concentration. | Positive. |
| `r_kpc` | number | kpc | Radius of the point. | Zero or more. |

- **Result:** A number. Unit: solar masses.
- **Errors:** The cell shows `#NUM!` when an input is out of range. Cause for this function: An input is not finite or is out of its limit. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.NFW_ENCLOSED_MASS_MSUN(1E12,200,5,50) | 266452104233
```

- **Method:** It uses the closed form of the NFW mass integral.

### `COSMO.NFW_CIRCULAR_VELOCITY_KM_S`

- **In plain words:** Tells you how fast a body orbits in an NFW halo at a distance from its centre, in km/s.
- **Call:** `=COSMO.NFW_CIRCULAR_VELOCITY_KM_S(mass_msun,radius_kpc,concentration,r_kpc)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mass_msun` | number | solar masses | Halo mass. | Positive. |
| `radius_kpc` | number | kpc | Halo radius. | Positive. |
| `concentration` | number | none | NFW concentration. | Positive. |
| `r_kpc` | number | kpc | Radius of the point. | Positive. |

- **Result:** A number. Unit: km/s.
- **Errors:** The cell shows `#NUM!` when an input is out of range. Cause for this function: An input is not finite or is out of its limit. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.NFW_CIRCULAR_VELOCITY_KM_S(1E12,200,5,50) | 151.392764473
```

- **Method:** It takes the square root of G times the enclosed mass over the radius.

### `COSMO.NFW_POTENTIAL_KM2_S2`

- **In plain words:** Tells you the gravity potential of an NFW halo at a distance from its centre, in km^2/s^2.
- **Call:** `=COSMO.NFW_POTENTIAL_KM2_S2(mass_msun,radius_kpc,concentration,r_kpc)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mass_msun` | number | solar masses | Halo mass. | Positive. |
| `radius_kpc` | number | kpc | Halo radius. | Positive. |
| `concentration` | number | none | NFW concentration. | Positive. |
| `r_kpc` | number | kpc | Radius of the point. | Positive. |

- **Result:** A number. Unit: km^2/s^2.
- **Errors:** The cell shows `#NUM!` when an input is out of range. Cause for this function: An input is not finite or is out of its limit. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.NFW_POTENTIAL_KM2_S2(1E12,200,5,50) | -72780.6482127
```

- **Method:** It uses the closed form of the NFW potential.

### `COSMO.NFW_CONVERT_CONCENTRATION`

- **In plain words:** Tells you the concentration of a halo when you measure its edge at a different overdensity.
- **Call:** `=COSMO.NFW_CONVERT_CONCENTRATION(concentration,overdensity_from,overdensity_to)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `concentration` | number | none | NFW concentration. | Positive. |
| `overdensity_from` | number | none | First overdensity. | Positive. |
| `overdensity_to` | number | none | Second overdensity. | Positive. |

- **Result:** A number. Unit: dimensionless.
- **Errors:** The cell shows `#NUM!` when an input is out of range. Cause for this function: An input is not finite or is out of its limit. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.NFW_CONVERT_CONCENTRATION(5,200,500) | 3.30515572185
```

- **Method:** It keeps the mass and the scale radius and solves for the new edge.

### `COSMO.HALO_CONCENTRATION`

- **In plain words:** Tells you the typical concentration of a halo of a given mass and redshift, from a named published relation.
- **Call:** `=COSMO.HALO_CONCENTRATION(key,mass_msun_per_h,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `key` | text | none | Relation name: `duffy2008_200c_full_z0_2`, `duttonmaccio2014_nfw_200c` or `duttonmaccio2014_nfw_vir`. | One of the names. |
| `mass_msun_per_h` | number | solar masses per h | Halo mass. | Positive. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: dimensionless.
- **Errors:** The cell shows `#NUM!` when an input is out of range. Cause for this function: `key` is not a known name, or `mass_msun_per_h` or `z` is out of its limit. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.HALO_CONCENTRATION("duffy2008_200c_full_z0_2",1E12,0) | 6.0523303932
```

- **Method:** It evaluates the fitted power law of the relation.

### `COSMO.HALO_MULTIPLICITY`

- **In plain words:** Tells you the share of mass in halos of a given size, from a named published mass function fit.
- **Call:** `=COSMO.HALO_MULTIPLICITY(key,sigma,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `key` | text | none | Set name: `tinker2008_table2_delta200`. | A known name. |
| `sigma` | number | none | Mass variance. | Positive. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: dimensionless.
- **Errors:** The cell shows `#NUM!` when an input is out of range. Cause for this function: `key` is not a known name, or `sigma` or `z` is out of its limit. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.HALO_MULTIPLICITY("tinker2008_table2_delta200",1,0) | 0.283208268705
```

- **Method:** It evaluates the fit of the set at `z`.

### `COSMO.COSMOLOGY_SET`

- **In plain words:** Gives you a published set of cosmological numbers by its key.
- **Call:** `=COSMO.COSMOLOGY_SET(key)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `key` | text | none | Set name: `planck2018_ttteee_lowe_lensing`, `planck2018_ttteee_lowe_lensing_bao`, `planck2015_ttteee_lowp_lensing_ext` or `wmap9_ecmb_bao_h0`. | A known name. |

- **Result:** One row: `h0` (km/s/Mpc), `om0`, `ode0`, `obH2`, `ocH2`, `nS`, `sigma8`, `Tcmb0` (K), `Neff`, sum of neutrino masses (eV), `ob0`. A value that the set does not give is `#NUM!`.
- **Errors:** The cell shows `#NUM!` when an input is out of range. Cause for this function: `key` is not a known name. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.COSMOLOGY_SET("planck2018_ttteee_lowe_lensing") | 67.36, 0.3153, 0.6847, 0.02237, 0.12, 0.9649, 0.8111, 2.7255, 3.046, 0.06, 0.0493016923285
```

- **Method:** It reads a table of published values.

### `COSMO.PROPER_KPC_PER_ARCSEC`

- **In plain words:** The length across the line of sight, in proper kpc, that one arcsecond covers at redshift `z`: `proper_kpc_per_arcmin` divided by 60.
- **Call:** `=COSMO.PROPER_KPC_PER_ARCSEC(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | see the meaning | Redshift. | Dimensionless, finite and at least 0. |

- **Result:** A number. Unit: kpc per arcsecond.
- **Errors:** The cell shows `#NUM!` when an input is out of range. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.PROPER_KPC_PER_ARCSEC(A1:C1,1) | 8.00870702569
```

- **Method:** It uses the distances of the model at the redshifts that you give.

### `COSMO.LOOKBACK_TIME_BETWEEN`

- **In plain words:** The time in Gyr from redshift `z2` to redshift `z1`, as one integral of dz / ((1+z) H(z)).
- **Call:** `=COSMO.LOOKBACK_TIME_BETWEEN(A1:C1,z1,z2)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z1` | number or one cell | see the meaning | First redshift. | Dimensionless, finite and at least 0. |
| `z2` | number or one cell | see the meaning | Second redshift. | Dimensionless, finite and at least 0. |

- **Result:** A number. Unit: Gyr.
- **Errors:** The cell shows `#NUM!` when an input is out of range. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.LOOKBACK_TIME_BETWEEN(A1:C1,0.5,1) | 2.6746990743
```

- **Method:** It uses the distances of the model at the redshifts that you give.

### `COSMO.SURVEY_COMOVING_VOLUME`

- **In plain words:** The comoving volume in Mpc^3 of a survey between `z1` and `z2` that covers `area_deg2` square degrees: `comoving_volume_between` times area over the whole sky (4 pi (180/pi)^2 square degrees).
- **Call:** `=COSMO.SURVEY_COMOVING_VOLUME(A1:C1,z_low,z_high,area_deg2)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z_low` | number or one cell | see the meaning | Lower redshift. | Dimensionless, finite and at least 0. |
| `z_high` | number or one cell | see the meaning | Upper redshift. | Dimensionless, finite and at least z_low. |
| `area_deg2` | number or one cell | see the meaning | Sky area in square degrees. | Positive. |

- **Result:** A number. Unit: Mpc^3.
- **Errors:** The cell shows `#NUM!` when an input is out of range. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.SURVEY_COMOVING_VOLUME(A1:C1,0.5,1,100) | 297770465.346
```

- **Method:** It uses the distances of the model at the redshifts that you give.

### `COSMO.LUMINOSITY_ERG_S`

- **In plain words:** The luminosity in erg/s from a flux in erg/s/cm^2: 4 pi D_L^2 F. For nu F_nu or lambda F_lambda it gives nu L_nu or lambda L_lambda at the rest frequency or wavelength. `f64` only.
- **Call:** `=COSMO.LUMINOSITY_ERG_S(A1:C1,z,flux_erg_s_cm2)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | see the meaning | Redshift. | Dimensionless, finite and greater than 0. |
| `flux_erg_s_cm2` | number or one cell | see the meaning | Flux in erg/s/cm^2. | Nonnegative. |

- **Result:** A number. Unit: erg/s.
- **Errors:** The cell shows `#NUM!` when an input is out of range. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.LUMINOSITY_ERG_S(A1:C1,1,1E-13) | 5.22403426288e+44
```

- **Method:** It uses the distances of the model at the redshifts that you give.

### `COSMO.FLUX_ERG_S_CM2`

- **In plain words:** The inverse of `luminosity_erg_s`. `f64` only.
- **Call:** `=COSMO.FLUX_ERG_S_CM2(A1:C1,z,luminosity_erg_s)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | see the meaning | Redshift. | Dimensionless, finite and greater than 0. |
| `luminosity_erg_s` | number or one cell | see the meaning | Luminosity in erg/s. | Nonnegative. |

- **Result:** A number. Unit: erg/s/cm^2.
- **Errors:** The cell shows `#NUM!` when an input is out of range. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.FLUX_ERG_S_CM2(A1:C1,1,1E45) | 1.91422940524e-13
```

- **Method:** It uses the distances of the model at the redshifts that you give.

### `COSMO.BAND_LUMINOSITY_ERG_S`

- **In plain words:** The luminosity in a rest-frame energy band from the flux in the same observed band, for a photon spectrum proportional to E^(-Gamma): 4 pi D_L^2 F (1+z)^(Gamma - 2). `photon_index` has no default. `f64` only.
- **Call:** `=COSMO.BAND_LUMINOSITY_ERG_S(A1:C1,z,flux_erg_s_cm2,photon_index)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | see the meaning | Redshift. | Dimensionless, finite and greater than 0. |
| `flux_erg_s_cm2` | number or one cell | see the meaning | Flux in erg/s/cm^2. | Nonnegative. |
| `photon_index` | number or one cell | see the meaning | Photon index of the power law. | Finite. |

- **Result:** A number. Unit: erg/s.
- **Errors:** The cell shows `#NUM!` when an input is out of range. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.BAND_LUMINOSITY_ERG_S(A1:C1,1,1E-13,1.7) | 4.24323434867e+44
```

- **Method:** It uses the distances of the model at the redshifts that you give.

### `COSMO.OMEGA_MATTER`

- **In plain words:** Tells you what share of the total density is matter at a redshift. Use it to see when matter ruled the universe.
- **Call:** `=COSMO.OMEGA_MATTER(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: dimensionless. A fraction with no unit.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `z` is not finite or is below 0. Or the total density is not above 0 at this `z`. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.OMEGA_MATTER(A1:C1,1) | 0.774193548387
```

- **Method:** It scales the matter density of today to this redshift and divides by the total.

### `COSMO.OMEGA_DARK_ENERGY`

- **In plain words:** Tells you what share of the total density is dark energy at a redshift. Use it to see when dark energy began to matter.
- **Call:** `=COSMO.OMEGA_DARK_ENERGY(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: dimensionless. A fraction with no unit.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `z` is not finite or is below 0. Or the total density is not above 0 at this `z`. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.OMEGA_DARK_ENERGY(A1:C1,1) | 0.225806451613
```

- **Method:** It scales the dark energy density to this redshift and divides by the total.

### `COSMO.OMEGA_PHOTON`

- **In plain words:** Tells you what share of the total density is light from the cosmic microwave background at a redshift. Use it for the early universe.
- **Call:** `=COSMO.OMEGA_PHOTON(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: dimensionless. A fraction with no unit. It is 0 for a model with no radiation.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `z` is not finite or is below 0. Or the total density is not above 0 at this `z`. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.OMEGA_PHOTON(A1:C1,1) | 0
```

- **Method:** It scales the photon density to this redshift and divides by the total.

### `COSMO.OMEGA_NEUTRINO`

- **In plain words:** Tells you what share of the total density is neutrinos at a redshift. Neutrinos are very light particles. Use it for the early universe.
- **Call:** `=COSMO.OMEGA_NEUTRINO(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: dimensionless. A fraction with no unit. It is 0 for a model with no radiation.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `z` is not finite or is below 0. Or the total density is not above 0 at this `z`. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.OMEGA_NEUTRINO(A1:C1,1) | 0
```

- **Method:** It scales the neutrino density to this redshift and divides by the total.

### `COSMO.OMEGA_CURVATURE`

- **In plain words:** Tells you what share of the total density comes from the bend of space at a redshift. It is 0 for a flat universe.
- **Call:** `=COSMO.OMEGA_CURVATURE(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: dimensionless. A fraction with no unit. It is above 0 for an open model and below 0 for a closed model.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `z` is not finite or is below 0. Or the total density is not above 0 at this `z`. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.OMEGA_CURVATURE(A1:C1,1) | 0
```

- **Method:** It scales the curvature term to this redshift and divides by the total.

### `COSMO.DARK_ENERGY_DENSITY_SCALE`

- **In plain words:** Tells you how much the dark energy density changed since today, at a redshift. Use it to compare dark energy models.
- **Call:** `=COSMO.DARK_ENERGY_DENSITY_SCALE(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: dimensionless. A number with no unit. It is 1 at redshift 0, and always 1 for a cosmological constant.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `z` is not finite or is below 0. Or the result does not fit in the number type. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.DARK_ENERGY_DENSITY_SCALE(A1:C1,1) | 1
```

- **Method:** It uses the closed formula of the dark energy model of `c`.

### `COSMO.DARK_ENERGY_W`

- **In plain words:** Tells you the pressure ratio of dark energy at a redshift. This ratio is called `w`. Use it to see how a dark energy model changes with time.
- **Call:** `=COSMO.DARK_ENERGY_W(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: dimensionless. The value of `w`, with no unit. It is -1 for a cosmological constant.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `z` is not finite or is below 0. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.DARK_ENERGY_W(A1:C1,1) | -1
```

- **Method:** It evaluates the `w` rule of the dark energy model of `c`.

### `COSMO.CRITICAL_DENSITY`

- **In plain words:** Tells you how much mass in each cubic metre makes the universe exactly flat, at a redshift. Use it to turn density fractions into real densities.
- **Call:** `=COSMO.CRITICAL_DENSITY(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: kg/m^3. The critical density in kg/m^3.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.CRITICAL_DENSITY(A1:C1,1) | 2.85320091612e-26
```

- **Method:** It computes three times the square of the Hubble parameter, divided by eight pi times the gravity constant.

### `COSMO.LOOKBACK_TIME`

- **In plain words:** Tells you how long ago the light of an object left it, when you know its redshift. Use it to say how old the light is.
- **Call:** `=COSMO.LOOKBACK_TIME(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: Gyr. The lookback time in Gyr.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.LOOKBACK_TIME(A1:C1,1) | 7.71533700361
```

- **Method:** It integrates the time step of the expansion from redshift 0 to `z`.

### `COSMO.AGE`

- **In plain words:** Tells you how old the universe was when the light of an object left it. Use it to date events in the history of the universe.
- **Call:** `=COSMO.AGE(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: Gyr. The age in Gyr.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.AGE(A1:C1,1) | 5.75164694345
```

- **Method:** It integrates the time step of the expansion from redshift `z` to the earliest time.

### `COSMO.TRANSVERSE_COMOVING_DISTANCE`

- **In plain words:** Tells you the distance to use to convert an angle on the sky into a length across the line of sight, today. It differs from the line-of-sight distance only in a curved universe.
- **Call:** `=COSMO.TRANSVERSE_COMOVING_DISTANCE(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: Mpc. The transverse comoving distance in Mpc.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.TRANSVERSE_COMOVING_DISTANCE(A1:C1,1) | 3303.82880589
```

- **Method:** It takes the comoving distance and bends it by the curvature of the model.

### `COSMO.COMOVING_VOLUME`

- **In plain words:** Tells you how much space lies inside a shell around us, up to a redshift, over the whole sky. Use it to count how many galaxies a survey can hold.
- **Call:** `=COSMO.COMOVING_VOLUME(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: Mpc^3. The comoving volume in Mpc^3.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.COMOVING_VOLUME(A1:C1,1) | 151057125321
```

- **Method:** It uses the volume of a sphere in flat space and the curved-space form for an open or closed model.

### `COSMO.DIFFERENTIAL_COMOVING_VOLUME`

- **In plain words:** Tells you how much space lies in a thin slice of redshift, in one patch of sky. Use it to predict how many objects a survey sees at each redshift.
- **Call:** `=COSMO.DIFFERENTIAL_COMOVING_VOLUME(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: Mpc^3 per unit redshift per steradian. The volume in Mpc^3 for each unit of redshift and each steradian (a steradian is a unit of sky area).
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.DIFFERENTIAL_COMOVING_VOLUME(A1:C1,1) | 26550755712.3
```

- **Method:** It multiplies the square of the transverse distance by the Hubble distance and the inverse expansion ratio.

### `COSMO.DISTANCE_MODULUS`

- **In plain words:** Tells you the difference between how bright an object looks and how bright it really is, in magnitudes. Use it to compare supernova data with a model.
- **Call:** `=COSMO.DISTANCE_MODULUS(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: mag. The distance modulus in magnitudes.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `z` is not finite or is below 0. Or the luminosity distance is 0, which happens at `z` = 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.DISTANCE_MODULUS(A1:C1,1) | 44.1002376555
```

- **Method:** It takes five times the base-10 logarithm of the luminosity distance in Mpc and adds 25.

### `COSMO.PROPER_KPC_PER_ARCMIN`

- **In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object was when its light left. Use it to turn an angle on an image into a real size.
- **Call:** `=COSMO.PROPER_KPC_PER_ARCMIN(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: kpc per arcminute. A length in kpc for each arcminute, at the time of emission.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.PROPER_KPC_PER_ARCMIN(A1:C1,1) | 480.522421541
```

- **Method:** It multiplies the angular diameter distance by the angle of one arcminute.

### `COSMO.COMOVING_KPC_PER_ARCMIN`

- **In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, measured as today. Use it for maps in comoving units.
- **Call:** `=COSMO.COMOVING_KPC_PER_ARCMIN(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: kpc per arcminute. A length in comoving kpc for each arcminute.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.COMOVING_KPC_PER_ARCMIN(A1:C1,1) | 961.044843083
```

- **Method:** It multiplies the transverse comoving distance by the angle of one arcminute.

### `COSMO.HUBBLE_TIME`

- **In plain words:** Tells you the basic time scale of the model: one divided by the Hubble constant. It is about the age of the universe.
- **Call:** `=COSMO.HUBBLE_TIME(A1:C1)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |

- **Result:** A number. Unit: Gyr. The Hubble time in Gyr (one Gyr is one billion years).
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: It does not fail. The model is checked when you make it. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.HUBBLE_TIME(A1:C1) | 13.9684603097
```

- **Method:** It divides a fixed constant by the Hubble constant.

### `COSMO.HUBBLE_DISTANCE`

- **In plain words:** Tells you the basic length scale of the model: the speed of light divided by the Hubble constant. Use it as a quick scale for distances.
- **Call:** `=COSMO.HUBBLE_DISTANCE(A1:C1)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |

- **Result:** A number. Unit: Mpc. The Hubble distance in Mpc.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: It does not fail. The model is checked when you make it. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.HUBBLE_DISTANCE(A1:C1) | 4282.7494
```

- **Method:** It divides the speed of light by the Hubble constant.

### `COSMO.COMOVING_DISTANCE_BETWEEN`

- **In plain words:** Tells you how far apart two objects are along the line of sight, when you know both redshifts.
- **Call:** `=COSMO.COMOVING_DISTANCE_BETWEEN(A1:C1,z1,z2)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z1` | number or one cell | none | Near redshift. | Finite and at least 0. |
| `z2` | number or one cell | none | Far redshift. | Finite and at least `z1`. |

- **Result:** A number. Unit: Mpc. The comoving distance between the two redshifts in Mpc.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.COMOVING_DISTANCE_BETWEEN(A1:C1,0.5,1.5) | 2475.2303703
```

- **Method:** It integrates the inverse expansion ratio from `z1` to `z2`.

### `COSMO.ANGULAR_DIAMETER_DISTANCE_BETWEEN`

- **In plain words:** Tells you the distance that links size and angle for an object at `z2` seen from an observer at `z1`. Use it for gravitational lenses.
- **Call:** `=COSMO.ANGULAR_DIAMETER_DISTANCE_BETWEEN(A1:C1,z1,z2)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z1` | number or one cell | none | Near redshift. | Finite and at least 0. |
| `z2` | number or one cell | none | Far redshift. | Finite and at least `z1`. |

- **Result:** A number. Unit: Mpc. The angular diameter distance in Mpc.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.ANGULAR_DIAMETER_DISTANCE_BETWEEN(A1:C1,0.5,1.5) | 990.09214812
```

- **Method:** It bends the comoving distance between the two redshifts by the curvature and divides by one plus `z2`.

### `COSMO.REDSHIFT_AT_COMOVING_DISTANCE`

- **In plain words:** Tells you the redshift of an object, when you know its comoving distance. Use it to turn a map position into a redshift.
- **Call:** `=COSMO.REDSHIFT_AT_COMOVING_DISTANCE(A1:C1,value)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `value` | number or one cell | Mpc | Comoving distance. | Finite and at least 0. |

- **Result:** A number. Unit: dimensionless. The redshift, no unit.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.REDSHIFT_AT_COMOVING_DISTANCE(A1:C1,3000) | 0.879440014912
```

- **Method:** It searches for the redshift with a bracket and bisection on `comoving_distance`.

### `COSMO.REDSHIFT_AT_LUMINOSITY_DISTANCE`

- **In plain words:** Tells you the redshift of an object, when you know its luminosity distance. Use it when you measure how bright a standard candle is.
- **Call:** `=COSMO.REDSHIFT_AT_LUMINOSITY_DISTANCE(A1:C1,value)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `value` | number or one cell | Mpc | Luminosity distance. | Finite and at least 0. |

- **Result:** A number. Unit: dimensionless. The redshift, no unit.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.REDSHIFT_AT_LUMINOSITY_DISTANCE(A1:C1,6000) | 0.9248879439
```

- **Method:** It searches for the redshift with a bracket and bisection on `luminosity_distance`.

### `COSMO.REDSHIFT_AT_DISTANCE_MODULUS`

- **In plain words:** Tells you the redshift of an object, when you know its distance modulus. Use it for supernova magnitudes.
- **Call:** `=COSMO.REDSHIFT_AT_DISTANCE_MODULUS(A1:C1,value)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `value` | number or one cell | mag | Distance modulus. | Finite. |

- **Result:** A number. Unit: dimensionless. The redshift, no unit.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `value` is not finite, or the distance it gives is not a finite number, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.REDSHIFT_AT_DISTANCE_MODULUS(A1:C1,44) | 0.963338989932
```

- **Method:** It turns the modulus into a luminosity distance and searches for the redshift.

### `COSMO.REDSHIFT_AT_LOOKBACK_TIME`

- **In plain words:** Tells you the redshift of an object, when you know how long ago its light left. Use it to turn a time into a redshift.
- **Call:** `=COSMO.REDSHIFT_AT_LOOKBACK_TIME(A1:C1,value)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `value` | number or one cell | Gyr | Lookback time. | Finite, at least 0 and below the age today. |

- **Result:** A number. Unit: dimensionless. The redshift, no unit.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.REDSHIFT_AT_LOOKBACK_TIME(A1:C1,5) | 0.494309721609
```

- **Method:** It searches for the redshift with a bracket and bisection on `lookback_time`.

### `COSMO.REDSHIFT_AT_AGE`

- **In plain words:** Tells you the redshift at which the universe had a given age. Use it to ask what redshift matches a time after the start.
- **Call:** `=COSMO.REDSHIFT_AT_AGE(A1:C1,value)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `value` | number or one cell | Gyr | Age of the universe. | Finite, above 0 and at most the age today. |

- **Result:** A number. Unit: dimensionless. The redshift, no unit.
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `value` is not finite or is not above 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.REDSHIFT_AT_AGE(A1:C1,5) | 1.21145382529
```

- **Method:** It searches for the redshift with a bracket and bisection on `age`.

### `COSMO.GROWTH_FACTOR`

- **In plain words:** Tells you how much matter clumps have grown at a redshift, compared with today. Use it to follow how galaxies form.
- **Call:** `=COSMO.GROWTH_FACTOR(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: dimensionless. 
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: The model has no Lambda dark energy, or it has radiation, or matter is not positive. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.GROWTH_FACTOR(A1:C1,1) | 0.611805753301
```

- **Method:** It solves the growth equation of matter in a Lambda universe with no radiation.

### `COSMO.GROWTH_RATE`

- **In plain words:** Tells you how fast matter clumps grow at a redshift. Use it to test models of gravity.
- **Call:** `=COSMO.GROWTH_RATE(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: dimensionless. 
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: The model has no Lambda dark energy, or it has radiation, or matter is not positive. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.GROWTH_RATE(A1:C1,1) | 0.869285121185
```

- **Method:** It takes the logarithmic slope of the growth factor.

### `COSMO.PARTICLE_HORIZON`

- **In plain words:** Tells you the farthest distance from which light could have reached us up to a redshift. It is a comoving distance.
- **Call:** `=COSMO.PARTICLE_HORIZON(A1:C1,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: Mpc. 
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `z` is not finite or is below 0, or the integral does not finish. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.PARTICLE_HORIZON(A1:C1,1) | 10850.9827154
```

- **Method:** It integrates the comoving distance from redshift z to the earliest time.

### `COSMO.SOUND_HORIZON`

- **In plain words:** Tells you how far sound waves travelled in the early universe, as a comoving distance. Use it as a standard ruler.
- **Call:** `=COSMO.SOUND_HORIZON(A1:E1,ob0,z)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `ob0` | number or one cell | none | Baryon share of the density today. | Finite, from 0 to `om0`. |
| `z` | number or one cell | none | Redshift. | Finite and at least 0. |

- **Result:** A number. Unit: Mpc. 
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `ob0` is outside 0 to `om0`, or the model has no photons (`t_cmb0` is 0), or `z` is not finite or is below 0. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.SOUND_HORIZON(A1:E1,0.049,1) | 1085.67213549
```

- **Method:** It integrates the sound speed of the photon and baryon fluid from redshift z to the earliest time.

### `COSMO.COMOVING_VOLUME_BETWEEN`

- **In plain words:** Tells you how much space lies between two redshifts, over the whole sky.
- **Call:** `=COSMO.COMOVING_VOLUME_BETWEEN(A1:C1,z1,z2)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model of the universe. | Finite numbers. Cells 1 to 3 give `h0`, `om0` and `ode0`. |
| `z1` | number or one cell | none | Near redshift. | Finite and at least 0. |
| `z2` | number or one cell | none | Far redshift. | Finite and at least `z1`. |

- **Result:** A number. Unit: Mpc^3. 
- **Errors:** The cell shows `#NUM!` when an input is out of range or there is no finite result. It shows `#VALUE!` when a search or an integral does not finish, or when a cell cannot be read as a number. Cause for this function: `z1` is below 0, or `z2` is below `z1`, or a value is not finite. Hover over the cell to read the message, then correct the input that it names.
- **Example:**

```text
=COSMO.COMOVING_VOLUME_BETWEEN(A1:C1,0.5,1.5) | 319878602629
```

- **Method:** It takes the difference of the two comoving volumes.

## Errors

| Failure | Excel cell | Hover message |
| --- | --- | --- |
| Invalid input (`INVALID_INPUT`) | `#NUM!` | Input name, when present, followed by the core reason |
| No finite value (`NO_VALUE`) | `#NUM!` | Core reason, with input name when present |
| Solver or integration failure (`NO_CONVERGENCE`) | `#VALUE!` | Core reason |
| Other `CosmoError` statuses, including bad calls | `#VALUE!` | Error reason |

Select or hover over an error cell to inspect its `CustomFunctions.Error` message. An invalid
redshift names `z`; distance modulus at zero explains that the luminosity distance is not greater
than zero. No current core status maps to `#N/A`. Exceptions other than `CosmoError`, including
WebAssembly traps and an unloaded runtime, pass through without this mapping.

- `#NUM!`: an input is out of range, or the result has no finite value. Correct the input that the hover message names.
- `#VALUE!`: a search or an integral did not finish, a cell has text, or another failure happened. Move the inputs into the range of the model.

## Number types

Excel gives only double precision (`f64`). Single precision (`f32`) is not in this language.

## Accuracy

The test replays each result through the add-in code and compares it with the Rust library, bit for bit. The Rust library is compared with values that mpmath computes at 60 digits. The largest measured error is 51.04 times the machine epsilon, scaled by the size of the test values, in double precision. These are test measurements, not a guarantee for the whole domain. Read the [validation report](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/validation-report.json). Excel may show fewer digits than the cell holds.

Not in this language: omega_matter_u, omega_matter_propagate, omega_dark_energy_u, omega_dark_energy_propagate, omega_photon_u, omega_photon_propagate, omega_neutrino_u, omega_neutrino_propagate, omega_curvature_u, omega_curvature_propagate, critical_density_u, critical_density_propagate, dark_energy_density_scale_u, dark_energy_density_scale_propagate, dark_energy_w_u, dark_energy_w_propagate, growth_factor_u, growth_factor_propagate, growth_rate_u, growth_rate_propagate, comoving_distance_u, comoving_distance_propagate, luminosity_distance_u, luminosity_distance_propagate, angular_diameter_distance_u, angular_diameter_distance_propagate, e_function_u, e_function_propagate, inv_e_function_u, inv_e_function_propagate, hubble_parameter_u, hubble_parameter_propagate, redshift_at_comoving_distance_u, redshift_at_comoving_distance_propagate, redshift_at_luminosity_distance_u, redshift_at_luminosity_distance_propagate, redshift_at_distance_modulus_u, redshift_at_distance_modulus_propagate, proper_kpc_per_arcmin_u, proper_kpc_per_arcmin_propagate, comoving_kpc_per_arcmin_u, comoving_kpc_per_arcmin_propagate, lookback_time_u, lookback_time_propagate, age_u, age_propagate, redshift_at_lookback_time_u, redshift_at_lookback_time_propagate, redshift_at_age_u, redshift_at_age_propagate, distance_modulus_u, distance_modulus_propagate, transfer_eh98_u, transfer_eh98_propagate, transfer_eh98_nowiggle_u, transfer_eh98_nowiggle_propagate, transverse_comoving_distance_u, transverse_comoving_distance_propagate, particle_horizon_u, particle_horizon_propagate, comoving_volume_u, comoving_volume_propagate, differential_comoving_volume_u, differential_comoving_volume_propagate, angular_diameter_distance_between_propagate, angular_diameter_distance_between_u, comoving_distance_between_propagate, comoving_distance_between_u, comoving_volume_between_propagate, comoving_volume_between_u., power_spectrum_eh98_u, power_spectrum_eh98_propagate, sigma8_from_amplitude_u, sigma8_from_amplitude_propagate, amplitude_from_sigma8_u, amplitude_from_sigma8_propagate, sound_horizon_u, sound_horizon_propagate

## Release notes

Newest first. Only changes that an Excel user can see are listed. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-cosmo/blob/main/CHANGELOG.d/_frame.md) has all changes.

- **Unreleased:** a C library is in the `capi/` folder. The XLL add-in calls it. You build both add-ins from a checkout.
- **0.1.1:** install the Office add-in with `npm install @ricemath/cosmo-excel`. If the registry does not have this version, build it from the source. Rust, Python and JavaScript have their releases.
- **0.1.0:** the Rust crate has the 31 functions that the add-ins give, in double precision.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cosmo/issues).

## Standard deviations in cells

Existing formulas do not change. A function name with `_U` at the end takes the same inputs in the same order, then one standard deviation for each input in the same order. The same name cannot work, because a cell holds one number. The result is one row of three cells: value, std_dev and note. The note is empty, or it is the text `near_limit: <input>` when the nominal value plus or minus 2 standard deviations leaves the range of an input. An empty standard deviation cell counts as 0. The cosmology range takes a second range of the same layout (the dark energy and kind cells are not used).

| Plain formula | With standard deviations |
|---|---|
| `=COSMO.LUMINOSITY_DISTANCE(A1:I1, 1)` | `=COSMO.LUMINOSITY_DISTANCE_U(A1:I1, 1, A2:I2, 0.01)` |

A refused call (a standard deviation that is negative or not a number, or a nominal value outside its range) shows `#NUM!` with the reason. An output without a usable uncertainty (a jump at a seam) shows `#N/A` with the reason. Every function of this page that is in scope in `docs/uncertainty-scope.md` has a `_U` form; `hubble_time` and `hubble_distance` take only the cosmology ranges. The XLL add-in does not have the `_U` functions yet.

| Function | Inputs, then one standard deviation for each |
|---|---|
| `COSMO.OMEGA_MATTER_U` | c, z, c_sd, z_sd |
| `COSMO.OMEGA_DARK_ENERGY_U` | c, z, c_sd, z_sd |
| `COSMO.OMEGA_PHOTON_U` | c, z, c_sd, z_sd |
| `COSMO.OMEGA_NEUTRINO_U` | c, z, c_sd, z_sd |
| `COSMO.OMEGA_CURVATURE_U` | c, z, c_sd, z_sd |
| `COSMO.CRITICAL_DENSITY_U` | c, z, c_sd, z_sd |
| `COSMO.DARK_ENERGY_DENSITY_SCALE_U` | c, z, c_sd, z_sd |
| `COSMO.DARK_ENERGY_W_U` | c, z, c_sd, z_sd |
| `COSMO.GROWTH_FACTOR_U` | c, z, c_sd, z_sd |
| `COSMO.GROWTH_RATE_U` | c, z, c_sd, z_sd |
| `COSMO.COMOVING_DISTANCE_U` | c, z, c_sd, z_sd |
| `COSMO.LUMINOSITY_DISTANCE_U` | c, z, c_sd, z_sd |
| `COSMO.ANGULAR_DIAMETER_DISTANCE_U` | c, z, c_sd, z_sd |
| `COSMO.E_FUNCTION_U` | c, z, c_sd, z_sd |
| `COSMO.INV_E_FUNCTION_U` | c, z, c_sd, z_sd |
| `COSMO.HUBBLE_PARAMETER_U` | c, z, c_sd, z_sd |
| `COSMO.REDSHIFT_AT_COMOVING_DISTANCE_U` | c, value, c_sd, value_sd |
| `COSMO.REDSHIFT_AT_LUMINOSITY_DISTANCE_U` | c, value, c_sd, value_sd |
| `COSMO.REDSHIFT_AT_DISTANCE_MODULUS_U` | c, value, c_sd, value_sd |
| `COSMO.DISTANCE_MODULUS_U` | c, z, c_sd, z_sd |
| `COSMO.PROPER_KPC_PER_ARCMIN_U` | c, z, c_sd, z_sd |
| `COSMO.COMOVING_KPC_PER_ARCMIN_U` | c, z, c_sd, z_sd |
| `COSMO.HUBBLE_TIME_U` | c, c_sd |
| `COSMO.LOOKBACK_TIME_U` | c, z, c_sd, z_sd |
| `COSMO.AGE_U` | c, z, c_sd, z_sd |
| `COSMO.REDSHIFT_AT_LOOKBACK_TIME_U` | c, value, c_sd, value_sd |
| `COSMO.REDSHIFT_AT_AGE_U` | c, value, c_sd, value_sd |
| `COSMO.HUBBLE_DISTANCE_U` | c, c_sd |
| `COSMO.TRANSVERSE_COMOVING_DISTANCE_U` | c, z, c_sd, z_sd |
| `COSMO.COMOVING_DISTANCE_BETWEEN_U` | c, z1, z2, c_sd, z1_sd, z2_sd |
| `COSMO.ANGULAR_DIAMETER_DISTANCE_BETWEEN_U` | c, z1, z2, c_sd, z1_sd, z2_sd |
| `COSMO.PARTICLE_HORIZON_U` | c, z, c_sd, z_sd |
| `COSMO.SOUND_HORIZON_U` | c, ob0, z, c_sd, ob0_sd, z_sd |
| `COSMO.COMOVING_VOLUME_U` | c, z, c_sd, z_sd |
| `COSMO.COMOVING_VOLUME_BETWEEN_U` | c, z1, z2, c_sd, z1_sd, z2_sd |
| `COSMO.DIFFERENTIAL_COMOVING_VOLUME_U` | c, z, c_sd, z_sd |
| `COSMO.TRANSFER_EH98_U` | k, omega_m, omega_b, h, t_cmb, k_sd, omega_m_sd, omega_b_sd, h_sd, t_cmb_sd |
| `COSMO.TRANSFER_EH98_NOWIGGLE_U` | k, omega_m, omega_b, h, t_cmb, k_sd, omega_m_sd, omega_b_sd, h_sd, t_cmb_sd |
| `COSMO.RECOMBINATION_REDSHIFT_HS96_U` | baryon_h2, matter_h2, baryon_h2_sd, matter_h2_sd |
| `COSMO.DRAG_REDSHIFT_EH98_U` | baryon_h2, matter_h2, baryon_h2_sd, matter_h2_sd |
| `COSMO.POWER_SPECTRUM_EH98_U` | c, k, z, n_s, amplitude, omega_b, t_cmb, c_sd, k_sd, z_sd, n_s_sd, amplitude_sd, omega_b_sd, t_cmb_sd |
| `COSMO.SIGMA8_FROM_AMPLITUDE_U` | c, n_s, amplitude, omega_b, t_cmb, c_sd, n_s_sd, amplitude_sd, omega_b_sd, t_cmb_sd |
| `COSMO.AMPLITUDE_FROM_SIGMA8_U` | c, n_s, sigma8, omega_b, t_cmb, c_sd, n_s_sd, sigma8_sd, omega_b_sd, t_cmb_sd |

## Technical notes

This part is for maintainers.

### `COSMO.TRANSFER_EH98`

- **In plain words:** Tells you how early pressure and gravity changed the strength of matter clumping across scales, including baryon oscillations.
- **Call:** `=COSMO.TRANSFER_EH98(k,omega_m,omega_b,h,t_cmb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | number or one cell | h/Mpc | Wavenumber. | Finite, above 0. |
| `omega_m` | number or one cell | none | Matter share of the density today. | Finite, above 0. |
| `omega_b` | number or one cell | none | Baryon share of the density today. | Finite, above 0, below `omega_m`. |
| `h` | number or one cell | none | Hubble constant divided by 100 km/s/Mpc. | Finite, above 0. |
| `t_cmb` | number or one cell | K | Temperature of the microwave background. | Finite, above 0. |

- **Result:** A number. Unit: none.
- **Errors:** The cell shows `#NUM!` when an input is out of range, and the hover message names the input. It shows `#VALUE!` when a cell cannot be read as a number.
- **Example:**

```text
=COSMO.TRANSFER_EH98(0.1,0.3,0.05,0.7,2.725) | 0.128660437738
```

- **Method:** It evaluates the fit of Eisenstein and Hu (1998).

### `COSMO.TRANSFER_EH98_NOWIGGLE`

- **In plain words:** Tells you the smooth change in matter clumping across scales, with the baryon oscillations removed.
- **Call:** `=COSMO.TRANSFER_EH98_NOWIGGLE(k,omega_m,omega_b,h,t_cmb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | number or one cell | h/Mpc | Wavenumber. | Finite, above 0. |
| `omega_m` | number or one cell | none | Matter share of the density today. | Finite, above 0. |
| `omega_b` | number or one cell | none | Baryon share of the density today. | Finite, above 0, below `omega_m`. |
| `h` | number or one cell | none | Hubble constant divided by 100 km/s/Mpc. | Finite, above 0. |
| `t_cmb` | number or one cell | K | Temperature of the microwave background. | Finite, above 0. |

- **Result:** A number. Unit: none.
- **Errors:** The cell shows `#NUM!` when an input is out of range, and the hover message names the input. It shows `#VALUE!` when a cell cannot be read as a number.
- **Example:**

```text
=COSMO.TRANSFER_EH98_NOWIGGLE(0.1,0.3,0.05,0.7,2.725) | 0.131257063308
```

- **Method:** It evaluates the no-wiggle fit of Eisenstein and Hu (1998).

### `COSMO.RECOMBINATION_REDSHIFT_HS96`

- **In plain words:** Estimates when the oldest freely travelling light was last scattered.
- **Call:** `=COSMO.RECOMBINATION_REDSHIFT_HS96(baryon_h2,matter_h2)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `baryon_h2` | number or one cell | none | Baryon share times h squared. | Finite, above 0. |
| `matter_h2` | number or one cell | none | Matter share times h squared. | Finite, above 0. |

- **Result:** A number. Unit: none (a redshift).
- **Errors:** The cell shows `#NUM!` when an input is out of range, and the hover message names the input. It shows `#VALUE!` when a cell cannot be read as a number.
- **Example:**

```text
=COSMO.RECOMBINATION_REDSHIFT_HS96(0.022,0.14) | 1092.18652737
```

- **Method:** It evaluates the fit of Hu and Sugiyama (1996).

### `COSMO.DRAG_REDSHIFT_EH98`

- **In plain words:** Estimates when matter stops being dragged along by light.
- **Call:** `=COSMO.DRAG_REDSHIFT_EH98(baryon_h2,matter_h2)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `baryon_h2` | number or one cell | none | Baryon share times h squared. | Finite, above 0. |
| `matter_h2` | number or one cell | none | Matter share times h squared. | Finite, above 0. |

- **Result:** A number. Unit: none (a redshift).
- **Errors:** The cell shows `#NUM!` when an input is out of range, and the hover message names the input. It shows `#VALUE!` when a cell cannot be read as a number.
- **Example:**

```text
=COSMO.DRAG_REDSHIFT_EH98(0.022,0.14) | 1019.63181969
```

- **Method:** It evaluates the fit of Eisenstein and Hu (1998).

### `COSMO.POWER_SPECTRUM_EH98`

- **In plain words:** Tells you how strongly matter clumps at a given size scale and redshift. Use it to compare a model with galaxy surveys.
- **Call:** `=COSMO.POWER_SPECTRUM_EH98(A1:C1,k,z,n_s,amplitude,omega_b,t_cmb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model: Lambda dark energy, no radiation (cells 1 to 9, kind 0 for flat). | Finite numbers. |
| `k` | number or one cell | h/Mpc | Wavenumber. | Finite, above 0. |
| `z` | number or one cell | none | Redshift. | Finite, at least 0. |
| `n_s` | number or one cell | none | Spectral index. | Finite. |
| `amplitude` | number or one cell | (Mpc/h)^(3+n_s) | Amplitude of the primordial spectrum. | Finite, above 0. |
| `omega_b` | number or one cell | none | Baryon share of the density today. | Finite, above 0. |
| `t_cmb` | number or one cell | K | Temperature of the microwave background. | Finite, above 0. |

- **Result:** A number. Unit: (Mpc/h)^3.
- **Errors:** The cell shows `#NUM!` when an input is out of range, and the hover message names the input. It shows `#VALUE!` when a cell cannot be read as a number.
- **Example:**

```text
=COSMO.POWER_SPECTRUM_EH98(A1:C1,0.1,0,0.96,25000,0.05,2.725) | 45.3764021343
```

- **Method:** It multiplies a power law by the square of the transfer function and of the growth factor.

### `COSMO.SIGMA8_FROM_AMPLITUDE`

- **In plain words:** Tells you how lumpy matter is inside spheres of 8 Mpc/h, for a given amplitude. Use it to check the amplitude against the usual sigma8 number.
- **Call:** `=COSMO.SIGMA8_FROM_AMPLITUDE(A1:C1,n_s,amplitude,omega_b,t_cmb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model: Lambda dark energy, no radiation (cells 1 to 9, kind 0 for flat). | Finite numbers. |
| `n_s` | number or one cell | none | Spectral index. | Finite. |
| `amplitude` | number or one cell | (Mpc/h)^(3+n_s) | Amplitude of the primordial spectrum. | Finite, above 0. |
| `omega_b` | number or one cell | none | Baryon share of the density today. | Finite, above 0. |
| `t_cmb` | number or one cell | K | Temperature of the microwave background. | Finite, above 0. |

- **Result:** A number. Unit: none.
- **Errors:** The cell shows `#NUM!` when an input is out of range, and the hover message names the input. It shows `#VALUE!` when a cell cannot be read as a number.
- **Example:**

```text
=COSMO.SIGMA8_FROM_AMPLITUDE(A1:C1,0.96,25000,0.05,2.725) | 0.0730170605086
```

- **Method:** It integrates the power spectrum with a top-hat window of 8 Mpc/h.

### `COSMO.AMPLITUDE_FROM_SIGMA8`

- **In plain words:** Tells you which amplitude gives a chosen sigma8. Use it to fix the size of the power spectrum from a measured sigma8.
- **Call:** `=COSMO.AMPLITUDE_FROM_SIGMA8(A1:C1,n_s,sigma8,omega_b,t_cmb)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | range of cells in one row | see the model table | The model: Lambda dark energy, no radiation (cells 1 to 9, kind 0 for flat). | Finite numbers. |
| `n_s` | number or one cell | none | Spectral index. | Finite. |
| `sigma8` | number or one cell | none | The wanted sigma8. | Finite, above 0. |
| `omega_b` | number or one cell | none | Baryon share of the density today. | Finite, above 0. |
| `t_cmb` | number or one cell | K | Temperature of the microwave background. | Finite, above 0. |

- **Result:** A number. Unit: (Mpc/h)^(3+n_s).
- **Errors:** The cell shows `#NUM!` when an input is out of range, and the hover message names the input. It shows `#VALUE!` when a cell cannot be read as a number.
- **Example:**

```text
=COSMO.AMPLITUDE_FROM_SIGMA8(A1:C1,0.96,0.8,0.05,2.725) | 3001036.60007
```

- **Method:** It inverts `COSMO.SIGMA8_FROM_AMPLITUDE`.

### How it works

The manifest selects namespace `COSMO` and the long-lived shared runtime page
`excel/src/functions.html`. That page loads Office.js and `register.js`. After `Office.onReady`, the
runtime fetches the wasm module, calls `setEngine`, installs the Excel error factory, and associates
every ID with its TypeScript function. `excel/generated/functions.json` is generated from the JSDoc
in `excel/src/`; it supplies Excel's names, argument help and result shapes. The gate checks that it
matches the source. Do not edit it by hand.

Each function reads the cosmology range and calls the JavaScript wrapper's `f64` member. The Rust
wasm dispatcher constructs and validates the model and calls the core calculation; TypeScript
computes no cosmological values. The core transcendental operations use `libm`. There are no runtime
npm dependencies. See [the wasm document](wasm.md) for the ABI, wrapper and module build.

### Lint and tests

Install host tools separately as an owner step; the gate never runs npm install:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select another tool prefix. `tools/gate.sh` uses that prefix, defaulting to
the path above. Run the gate with `nice -n 10 tools/gate.sh`. Its Excel steps check:

- `functions-json --check`: generated metadata agrees with JSDoc.
- Strict TypeScript checking of the runtime and Node tests, including erasable syntax.
- ESLint with strict type-aware rules, warnings as errors, and Prettier over `excel/`.
- `check-manifest`: XML structure, namespace, resources and placeholder URLs.
- Every `excel/tests/*.test.ts` under Node, over the built wasm module: dispatch,
  native result replay with equal bits, errors, registration, build and this document.
- The add-in build into `target/excel/dist`.

Missing host tools or wasm artifacts produce `SKIPPED:` messages; they do not prove those checks
passed. No Excel installation is needed for the Node tests. A lint exception uses only `//
eslint-disable-next-line <rule> -- <reason>`.

To run just the documentation tests after staging the module:

```sh
RICEMATH_COSMO_WASM="$PWD/target/wasm/ricemath_cosmo_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

`docs.test.ts` checks output and mismatch line numbers, source equality, function IDs and required
sections. Child processes time out after 10 seconds; tests run in under a minute.

### Example source

Set `A1:C1` to `70, 0.3, 0.7`. Values use 12 significant digits and the units above; Excel may
display fewer digits. Errors include their hover messages. The final formula uses the smallest
positive double (`5E-324`) to exercise solver failure.

Run the source with Node 22's TypeScript stripping:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_cosmo_wasm.wasm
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
  halo_radius_kpc,
  nfw_circular_velocity_km_s,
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
  ["=COSMO.HALO_RADIUS_KPC(A1:C1,1,1E12,200)", (): number => halo_radius_kpc(c, 1, 1e12, 200)],
  [
    "=COSMO.NFW_CIRCULAR_VELOCITY_KM_S(1E12,200,5,50)",
    (): number => nfw_circular_velocity_km_s(1e12, 200, 5, 50),
  ],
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

## Settings

Settings are not available in this language. Use the C library, Python, R, Perl, Java, C# or MATLAB/Octave for the settings record and the config text.

Worksheet functions pass numeric cosmology ranges. Opaque mutable settings handles
cannot be passed as cell values, and shared mutation has no worksheet dependency
representation. Use explicit ranges and halo relation keys instead.
`COSMO.SET_PARAMS(key, use_radiation)` returns a flat Lambda range from a named set;
zero omits radiation and a nonzero integer includes it when the set supplies both
radiation inputs. Its dark energy density is derived with that radiation included.
`COSMO.COSMOLOGY_SET(key)` supplies nominal values, without the C record's asymmetric
errors. The worksheet WebAssembly ABI exports neither catalog enumeration nor
settings metadata. See [language coverage](language-coverage.md) for each exclusion.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
