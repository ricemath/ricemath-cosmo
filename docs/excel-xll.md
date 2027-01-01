# Excel XLL

This page has the install steps and the technical text of the XLL add-in. The [Excel page](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel.md) lists every function with plain words, inputs, errors and examples.

## Install

The XLL supports **64-bit Excel for Windows only**. It is not signed and is not
published. It calls the f64 C library; there is no separate numerical implementation.
The add-in is never code-signed. The build steps that make `ricemath_cosmo.xll` are in
[Build](#build) under Technical notes.

Windows SmartScreen or Excel may warn about an unsigned add-in. Install it as follows:

1. Copy `ricemath_cosmo.xll` to a trusted folder on the Windows computer.
2. For a downloaded file, right-click the copied XLL, select **Properties**, tick
   **Unblock**, then select **Apply** and **OK** before adding it to Excel.
   Unblock is shown only when Windows has marked the file as downloaded.
3. In 64-bit Excel, select **File > Options > Add-ins**. In **Manage**, select
   **Excel Add-ins**, then **Go > Browse**. Choose the XLL and enable its checkbox.
4. Load only one COSMO add-in. If Excel or Windows policy blocks unsigned
   add-ins, you must change that policy before installation.

## Which route

Use the Office.js add-in where that route is available on Excel web, Mac and
Windows. Use the XLL for Windows desktop without a web server. The native route
is intended to be faster on large sheets; no comparative timing is claimed here.
Both routes use the same names, `COSMO.<ID>`, so load only one of them.

## Functions

Every function takes `c`, a range of 3 through 9 numeric cells, read in row order.
A single row or column is convenient. The entries are:

| Position | Value | Unit or code | Default if omitted or blank |
|---|---|---|---|
| 1 | H0 | km/s/Mpc, positive | required |
| 2 | Om0 | matter density fraction | required |
| 3 | Ode0 | dark energy density fraction; ignored for flat models | required |
| 4 | Tcmb0 | K | 0 (no radiation) |
| 5 | Neff | massless neutrino effective species count | 0 |
| 6 | dark energy | 0 = Lambda, 1 = constant w, 2 = w0wa | 0 |
| 7 | w0 | dimensionless; also the constant w | -1 |
| 8 | wa | dimensionless | 0 |
| 9 | kind | 0 = flat, 1 = curved | 1 |

The range order differs from the C struct order. For kind 0, the core derives
Ode0. Redshifts `z`, `z1` and `z2` are dimensionless and nonnegative. Inverse
functions take a target `value` with the unit shown below. `ob0` is the present
baryon density fraction. All C names below use double precision. See the
[C API](c-api.md) for model validation and error details.

| Excel name | Arguments after c (units) | Result unit | C function |
|---|---|---|---|
| `COSMO.OMEGA_MATTER` | z (dimensionless) | dimensionless | `rm_cosmo_omega_matter` |
| `COSMO.OMEGA_DARK_ENERGY` | z (dimensionless) | dimensionless | `rm_cosmo_omega_dark_energy` |
| `COSMO.OMEGA_PHOTON` | z (dimensionless) | dimensionless | `rm_cosmo_omega_photon` |
| `COSMO.OMEGA_NEUTRINO` | z (dimensionless) | dimensionless | `rm_cosmo_omega_neutrino` |
| `COSMO.OMEGA_CURVATURE` | z (dimensionless) | dimensionless | `rm_cosmo_omega_curvature` |
| `COSMO.CRITICAL_DENSITY` | z (dimensionless) | kg/m^3 | `rm_cosmo_critical_density` |
| `COSMO.DARK_ENERGY_DENSITY_SCALE` | z (dimensionless) | dimensionless | `rm_cosmo_dark_energy_density_scale` |
| `COSMO.DARK_ENERGY_W` | z (dimensionless) | dimensionless | `rm_cosmo_dark_energy_w` |
| `COSMO.GROWTH_FACTOR` | z (dimensionless) | dimensionless | `rm_cosmo_growth_factor` |
| `COSMO.GROWTH_RATE` | z (dimensionless) | dimensionless | `rm_cosmo_growth_rate` |
| `COSMO.COMOVING_DISTANCE` | z (dimensionless) | Mpc | `rm_cosmo_comoving_distance` |
| `COSMO.LUMINOSITY_DISTANCE` | z (dimensionless) | Mpc | `rm_cosmo_luminosity_distance` |
| `COSMO.ANGULAR_DIAMETER_DISTANCE` | z (dimensionless) | Mpc | `rm_cosmo_angular_diameter_distance` |
| `COSMO.E_FUNCTION` | z (dimensionless) | dimensionless | `rm_cosmo_e_function` |
| `COSMO.INV_E_FUNCTION` | z (dimensionless) | dimensionless | `rm_cosmo_inv_e_function` |
| `COSMO.HUBBLE_PARAMETER` | z (dimensionless) | km/s/Mpc | `rm_cosmo_hubble_parameter` |
| `COSMO.REDSHIFT_AT_COMOVING_DISTANCE` | value (Mpc) | dimensionless | `rm_cosmo_redshift_at_comoving_distance` |
| `COSMO.REDSHIFT_AT_LUMINOSITY_DISTANCE` | value (Mpc) | dimensionless | `rm_cosmo_redshift_at_luminosity_distance` |
| `COSMO.REDSHIFT_AT_DISTANCE_MODULUS` | value (magnitudes) | dimensionless | `rm_cosmo_redshift_at_distance_modulus` |
| `COSMO.DISTANCE_MODULUS` | z (dimensionless) | magnitudes | `rm_cosmo_distance_modulus` |
| `COSMO.PROPER_KPC_PER_ARCMIN` | z (dimensionless) | kpc/arcminute | `rm_cosmo_proper_kpc_per_arcmin` |
| `COSMO.COMOVING_KPC_PER_ARCMIN` | z (dimensionless) | kpc/arcminute | `rm_cosmo_comoving_kpc_per_arcmin` |
| `COSMO.HUBBLE_TIME` | none | Gyr | `rm_cosmo_hubble_time` |
| `COSMO.LOOKBACK_TIME` | z (dimensionless) | Gyr | `rm_cosmo_lookback_time` |
| `COSMO.AGE` | z (dimensionless) | Gyr | `rm_cosmo_age` |
| `COSMO.REDSHIFT_AT_LOOKBACK_TIME` | value (Gyr) | dimensionless | `rm_cosmo_redshift_at_lookback_time` |
| `COSMO.REDSHIFT_AT_AGE` | value (Gyr) | dimensionless | `rm_cosmo_redshift_at_age` |
| `COSMO.HUBBLE_DISTANCE` | none | Mpc | `rm_cosmo_hubble_distance` |
| `COSMO.TRANSVERSE_COMOVING_DISTANCE` | z (dimensionless) | Mpc | `rm_cosmo_transverse_comoving_distance` |
| `COSMO.COMOVING_DISTANCE_BETWEEN` | z1, z2 (dimensionless) | Mpc | `rm_cosmo_comoving_distance_between` |
| `COSMO.ANGULAR_DIAMETER_DISTANCE_BETWEEN` | z1, z2 (dimensionless) | Mpc | `rm_cosmo_angular_diameter_distance_between` |
| `COSMO.PARTICLE_HORIZON` | z (dimensionless) | Mpc | `rm_cosmo_particle_horizon` |
| `COSMO.SOUND_HORIZON` | ob0, z (dimensionless) | Mpc | `rm_cosmo_sound_horizon` |
| `COSMO.COMOVING_VOLUME` | z (dimensionless) | Mpc^3 | `rm_cosmo_comoving_volume` |
| `COSMO.COMOVING_VOLUME_BETWEEN` | z1, z2 (dimensionless) | Mpc^3 | `rm_cosmo_comoving_volume_between` |
| `COSMO.DIFFERENTIAL_COMOVING_VOLUME` | z (dimensionless) | Mpc^3/redshift/steradian | `rm_cosmo_differential_comoving_volume` |
| `COSMO.POWER_SPECTRUM_EH98` | k, z, n_s, amplitude, omega_b, t_cmb | (Mpc/h)^3 | `rm_cosmo_power_spectrum_eh98` |
| `COSMO.TRANSFER_EH98` | k, omega_m, omega_b, h, t_cmb | dimensionless | `rm_cosmo_transfer_eh98` |
| `COSMO.TRANSFER_EH98_NOWIGGLE` | k, omega_m, omega_b, h, t_cmb | dimensionless | `rm_cosmo_transfer_eh98_nowiggle` |
| `COSMO.RECOMBINATION_REDSHIFT_HS96` | omega_b_h2, omega_m_h2 | dimensionless | `rm_cosmo_recombination_redshift_hs96` |
| `COSMO.DRAG_REDSHIFT_EH98` | omega_b_h2, omega_m_h2 | dimensionless | `rm_cosmo_drag_redshift_eh98` |
| `COSMO.SIGMA8_FROM_AMPLITUDE` | n_s, amplitude, omega_b, t_cmb | dimensionless | `rm_cosmo_sigma8_from_amplitude` |
| `COSMO.AMPLITUDE_FROM_SIGMA8` | n_s, sigma8, omega_b, t_cmb | (Mpc/h)^(3+n_s) | `rm_cosmo_amplitude_from_sigma8` |

Growth factor and rate require Lambda dark energy, no radiation and positive
matter. Sound horizon requires a valid baryon fraction and nonzero photon
radiation. Between-redshift functions take the lower redshift first.

## Errors

`#NUM!` means invalid numerical input or no value at that input, including an
invalid model or a distance modulus at zero redshift. A model range with fewer
than 3 or more than 9 cells also gives `#NUM!`.

`#VALUE!` means a range cannot be coerced, a required cell contains text or another
nonnumeric type, or the core reports another failure such as nonconvergence.
Only optional model cells may be blank. The XLL does not return the C error-detail
struct to Excel.

## Sets and halos functions

These functions have the names and the arguments of the same functions in `docs/excel.md`. They have no `_U` form. `c` is the cosmology range of the first section. A text argument (`key`) is a text cell with the name of the set or relation. A name that is not known gives `#NUM!`, and a cell that is not text gives `#VALUE!`. `COSMO.COSMOLOGY_SET` gives one row of 11 cells; a value that the set does not give is `#NUM!` in its cell.

| Excel name | Arguments (units) | Result unit | C function |
| --- | --- | --- | --- |
| `COSMO.VIRIAL_OVERDENSITY_BN98` | c, z (dimensionless) | dimensionless | `rm_cosmo_virial_overdensity_bn98` |
| `COSMO.HALO_RADIUS_KPC` | c, z, mass_msun (solar masses), overdensity | kpc | `rm_cosmo_halo_radius_kpc` |
| `COSMO.HALO_MASS_MSUN` | c, z, radius_kpc (kpc), overdensity | solar masses | `rm_cosmo_halo_mass_msun` |
| `COSMO.NFW_DENSITY_MSUN_KPC3` | mass_msun, radius_kpc, concentration, r_kpc | solar masses/kpc^3 | `rm_cosmo_nfw_density_msun_kpc3` |
| `COSMO.NFW_ENCLOSED_MASS_MSUN` | mass_msun, radius_kpc, concentration, r_kpc | solar masses | `rm_cosmo_nfw_enclosed_mass_msun` |
| `COSMO.NFW_CIRCULAR_VELOCITY_KM_S` | mass_msun, radius_kpc, concentration, r_kpc | km/s | `rm_cosmo_nfw_circular_velocity_km_s` |
| `COSMO.NFW_POTENTIAL_KM2_S2` | mass_msun, radius_kpc, concentration, r_kpc | km^2/s^2 | `rm_cosmo_nfw_potential_km2_s2` |
| `COSMO.NFW_CONVERT_CONCENTRATION` | concentration, overdensity_from, overdensity_to | dimensionless | `rm_cosmo_nfw_convert_concentration` |
| `COSMO.HALO_CONCENTRATION` | key, mass_msun_per_h (solar masses per h), z | dimensionless | `rm_cosmo_halo_concentration` |
| `COSMO.HALO_MULTIPLICITY` | key, sigma, z | dimensionless | `rm_cosmo_halo_multiplicity` |
| `COSMO.COSMOLOGY_SET` | key | h0 (km/s/Mpc), om0, ode0, obH2, ocH2, nS, sigma8, Tcmb0 (K), Neff, sum of neutrino masses (eV), ob0 | `rm_cosmo_set_values_of` |
| `COSMO.PROPER_KPC_PER_ARCSEC` | c, z (dimensionless) | kpc/arcsecond | `rm_cosmo_proper_kpc_per_arcsec` |
| `COSMO.LOOKBACK_TIME_BETWEEN` | c, z1, z2 (dimensionless) | Gyr | `rm_cosmo_lookback_time_between` |
| `COSMO.SURVEY_COMOVING_VOLUME` | c, z_low, z_high (dimensionless), area_deg2 (square degrees) | Mpc^3 | `rm_cosmo_survey_comoving_volume` |
| `COSMO.LUMINOSITY_ERG_S` | c, z (dimensionless), flux_erg_s_cm2 (erg/s/cm^2) | erg/s | `rm_cosmo_luminosity_erg_s` |
| `COSMO.FLUX_ERG_S_CM2` | c, z (dimensionless), luminosity_erg_s (erg/s) | erg/s/cm^2 | `rm_cosmo_flux_erg_s_cm2` |
| `COSMO.BAND_LUMINOSITY_ERG_S` | c, z (dimensionless), flux_erg_s_cm2 (erg/s/cm^2), photon_index | erg/s | `rm_cosmo_band_luminosity_erg_s` |

The harness compares the halo and NFW functions with `tests/data/halo.tsv` (read in place) with the tolerance of `tests/halo.rs`, the other functions with the C library and with identities, and tests one invalid input for each function.

## Catalogue and metadata

These functions need no model argument and have no `_U` form.
See [the package README](../excel-xll/README.md) for row layouts and examples.

| Excel name | Arguments | Result | C function |
| --- | --- | --- | --- |
| `COSMO.SET_COUNT` | none | Number of cosmology sets | `rm_cosmo_set_count` |
| `COSMO.SET_KEY` | zero-based integer index | Set key text | `rm_cosmo_set_key` |
| `COSMO.SET_PARAMS` | key, use_radiation (0 or 1) | Nine-cell model range | `rm_cosmo_set_params` |
| `COSMO.SETTINGS_INFO_COUNT` | none | Number of settings metadata rows | `rm_cosmo_settings_info_count` |
| `COSMO.SETTINGS_INFO` | zero-based integer index | Eleven-cell metadata row | `rm_cosmo_settings_info` |
| `COSMO.VERSION` | none | Version text | `rm_cosmo_version` |

The XLL exposes numeric model ranges, with no opaque settings object handles.
The settings functions that require caller-owned opaque C memory have individual
technical reasons in [language coverage](language-coverage.md).
The metadata functions above require no settings object. Invalid indexes give
`#NUM!`; a set key that is not text gives `#VALUE!`.

## Example

Put `70, 0.3, 0.7, 0, 0, 0, -1, 0, 1` into nine consecutive cells and name that
range `c`. This is curved-kind Lambda with zero curvature and no radiation.
Enter the formulas shown below with a leading `=`. The harness calls the exported
UDFs for distance, time and Hubble modules and prints numbers with 12 significant
digits (`%.12g`, with trailing zeros omitted). The final call demonstrates an error.

<!-- expected output of the XLL harness example -->
```text
COSMO.LUMINOSITY_DISTANCE(c,1) = 6607.65761177 Mpc
COSMO.AGE(c,0) = 13.4669839471 Gyr
COSMO.HUBBLE_PARAMETER(c,1) = 123.247718032 km/s/Mpc
COSMO.DISTANCE_MODULUS(c,0) = #NUM!
```

### Structure functions

`=COSMO.POWER_SPECTRUM_EH98(c,0.1,0,0.96,25000,0.05,2.725)` gives approximately 45.3764021343 for a flat model with H0 = 70 and Omega_m = 0.3. The result is in (Mpc/h)^3. Inputs after c are k in h/Mpc, redshift, spectral index, amplitude in (Mpc/h)^(3+n_s), baryon fraction and CMB temperature in K.

`=COSMO.SIGMA8_FROM_AMPLITUDE(c,0.96,25000,0.05,2.725)` gives approximately 0.0730170605086. The result is dimensionless at redshift zero in spheres of radius 8 Mpc/h. Inputs after c are spectral index, amplitude, baryon fraction and temperature.

`=COSMO.AMPLITUDE_FROM_SIGMA8(c,0.96,0.8,0.05,2.725)` gives approximately 3001036.60007. The result is in (Mpc/h)^(3+n_s). Inputs after c are spectral index, dimensionless sigma8, baryon fraction and temperature. The harness checks these example rows against the independent reference file.

The sigma8 conversions integrate over [1e-5, 30] h/Mpc, with no infinite-band accuracy guarantee. Invalid arguments give `#NUM!`; integration failures give `#VALUE!`. All XLL numeric arguments use double precision.

### Standard deviations in cells

Existing formulas do not change. Beside each function above, the XLL registers a function with `_U` at the end. The same name cannot work, because a cell holds one number. A `_U` function takes the inputs of the plain function in the same order, then one standard deviation for each input in the same order. The cosmology range is one input, and its standard deviations go in a second range with the same cell layout (the dark energy code and the kind cells are not read). An empty standard deviation cell counts as 0.

The result is one row of three cells: value, std_dev and note. The value has the same bits as the plain formula. The note is empty, or it is the text `near_limit: <input>` when the nominal value plus or minus 2 standard deviations of that input leaves its range. A std_dev that is negative, infinite or not a number gives `#NUM!`, as does a nominal value outside its range. An output that is not available (a jump at a seam) gives `#N/A` in the first two cells and the reason in the note cell.

- Plain formula: `=COSMO.LUMINOSITY_DISTANCE(c, 1)`
- With standard deviations: `=COSMO.LUMINOSITY_DISTANCE_U(c, 1, c_sd, 0.01)`, where `c_sd` is a second range of nine cells (for example 0.7 for H0, 0 elsewhere).

The harness compares value and std_dev of every `_U` function with `tests/data/uncertain_reference.tsv`. Every function of the first table has a `_U` form (the functions of the table of sets and halos below have none); the argument lists follow the plain list, with the standard deviations after all inputs. The list of the add-in in `docs/excel.md` gives the same arguments.

Not in this language: omega_matter_u, omega_matter_propagate, omega_dark_energy_u, omega_dark_energy_propagate, omega_photon_u, omega_photon_propagate, omega_neutrino_u, omega_neutrino_propagate, omega_curvature_u, omega_curvature_propagate, critical_density_u, critical_density_propagate, dark_energy_density_scale_u, dark_energy_density_scale_propagate, dark_energy_w_u, dark_energy_w_propagate, growth_factor_u, growth_factor_propagate, growth_rate_u, growth_rate_propagate, comoving_distance_u, comoving_distance_propagate, luminosity_distance_u, luminosity_distance_propagate, angular_diameter_distance_u, angular_diameter_distance_propagate, e_function_u, e_function_propagate, inv_e_function_u, inv_e_function_propagate, hubble_parameter_u, hubble_parameter_propagate, redshift_at_comoving_distance_u, redshift_at_comoving_distance_propagate, redshift_at_luminosity_distance_u, redshift_at_luminosity_distance_propagate, redshift_at_distance_modulus_u, redshift_at_distance_modulus_propagate, proper_kpc_per_arcmin_u, proper_kpc_per_arcmin_propagate, comoving_kpc_per_arcmin_u, comoving_kpc_per_arcmin_propagate, lookback_time_u, lookback_time_propagate, age_u, age_propagate, redshift_at_lookback_time_u, redshift_at_lookback_time_propagate, redshift_at_age_u, redshift_at_age_propagate, distance_modulus_u, distance_modulus_propagate, transfer_eh98_u, transfer_eh98_propagate, transfer_eh98_nowiggle_u, transfer_eh98_nowiggle_propagate, transverse_comoving_distance_u, transverse_comoving_distance_propagate, particle_horizon_u, particle_horizon_propagate, comoving_volume_u, comoving_volume_propagate, differential_comoving_volume_u, differential_comoving_volume_propagate., power_spectrum_eh98_u, power_spectrum_eh98_propagate, sigma8_from_amplitude_u, sigma8_from_amplitude_propagate, amplitude_from_sigma8_u, amplitude_from_sigma8_propagate, sound_horizon_u, sound_horizon_propagate

## Technical notes

### Build

Run from the repository root. The gate builds with mingw-w64
(`x86_64-w64-mingw32-gcc`) and the Rust `x86_64-pc-windows-gnu` target. It needs
Wine for execution and clang-tidy and cppcheck for the analysis steps. Missing
optional tools or targets are reported as skipped by the gate.

```sh
nice -n 10 tools/gate.sh
```

The output is `target/xll/ricemath_cosmo.xll`. The gate builds the static C library
with these commands, then links it into the XLL and harness:

```sh
cargo build --offline --locked -j 2 --release \
  --target x86_64-pc-windows-gnu -p ricemath-cosmo-capi
cargo rustc --offline --locked -j 2 --release \
  --target x86_64-pc-windows-gnu -p ricemath-cosmo-capi \
  --crate-type staticlib -- --print native-static-libs
```

The second command supplies the native system library link flags. The gate uses
`-shared -static-libgcc` for the XLL, and links both programs against
`target/x86_64-pc-windows-gnu/release/libricemath_cosmo_capi.a`.
There is no signing step or certificate placeholder in the build.

### The declarations

`excel-xll/src/xll_abi.h` contains our own declarations written from interoperability
facts in the public Excel C API reference, as recorded in
[PROVENANCE.md](../PROVENANCE.md). No Microsoft SDK file is in the tree, fetched,
or copied. These declarations are project text under MIT OR Apache-2.0; they are
not a redistribution of an SDK header.

Compile-time size checks pin the Windows x64 layout: 8-byte pointers, 2-byte
XCHAR, the XLOPER12 tag at byte 24 and total size 32 bytes. The harness checks
registration names, argument shapes, help, callbacks and error handling. These
checks do not replace a test in a real Excel installation.

### Lint and tests

The cross compiler uses these flags for both the XLL and harness:

```text
-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror
-Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes
-Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef
-Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
-Icapi/include -Iexcel-xll/src
```

The gate runs clang-tidy with `excel-xll/.clang-tidy`, the Windows GNU target and
mingw system includes. It runs cppcheck with `--platform=win64`,
`--enable=warning,style,performance,portability`, `--error-exitcode=1`,
`--inline-suppr`, `--std=c11` and `-D_WIN64`. A justified exception must use
`// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

The harness includes `replay.h` and `docs.h` in its translation unit. It verifies
each registered function, replays f64 fixture results against the exported UDFs,
and checks every function-table ID and the example below. The fixture results
come from the existing fixture replay program, without hand-entered values:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-cosmo-wasm \
  --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all \
  WINEDLLOVERRIDES="mscoree,mshtml=" \
  wine target/xll/harness.exe target/xll/ricemath_cosmo.xll \
  target/xll/fixture_results.tsv tests/fixtures
```

The Wine prefix stays in `target/xll/wine`; the DLL overrides disable Mono and
HTML engine loading. Run from the repository root so `docs/excel-xll.md` resolves.
A changed example line fails with the first differing document line, its expected
text and its actual text. Missing, duplicate or unknown function-table IDs fail.
A successful full gate ends with `GATE GREEN`.
