# The Go package

## Status

The Go port has nine parts. All nine parts are done.

| Part | Content | State |
|---|---|---|
| 1 | package layout, `Float`, error types | done |
| 2 | dark energy, radiation, `Cosmology`, density parameters | done |
| 3 | expansion rate and Hubble functions | done |
| 4 | the integrator and the comoving and angular distances | done |
| 5 | times, transverse distance, volumes, angular scales | done |
| 6 | fixture replay tests | done |
| 7 | the five inverse redshift functions and the check of the function list | done |
| 8 | this document, a checked example, the README line | done |
| 9 | a cgo package over the C library | done |

## Use

The module path is `ricemath.com/cosmo` and the package is `cosmo`. It needs Go 1.24
or newer. It uses the standard library only.

Install the package from the module proxy:

```text
go get ricemath.com/cosmo@latest
```

The user page is [go/README.md](../go/README.md). The package page is https://pkg.go.dev/ricemath.com/cosmo.

## API

Each function takes a pointer to the model, `*Cosmology[T]`, and returns the value and an `error`. The type
parameter `T` is `float32` or `float64`, from the type set `Float`. The units are those of the Rust crate:
km/s/Mpc for `H0`, Mpc for distances, Gyr for times, kg/m^3 for densities, and kpc/arcmin for angular scales.

`DarkEnergy` is a struct with a `Kind` (`DarkEnergyLambda`, `DarkEnergyConstantW`, `DarkEnergyW0Wa`). Make it
with the constructors `Lambda`, `ConstantW` and `W0Wa`. `NewCosmology` is `Cosmology::new`; `Flat` is
`Cosmology::flat`.

| Rust | Go |
|---|---|
| `Cosmology`, `Cosmology::flat`, `Cosmology::new` | `Cosmology`, `Flat`, `NewCosmology` |
| `DarkEnergy::{Lambda, ConstantW, W0Wa}` | `DarkEnergy`, `Lambda`, `ConstantW`, `W0Wa` |
| `Radiation` | `Radiation`, `NewRadiation`, `NoRadiation` |
| `Float` | `Float` |
| `Error::{InvalidInput, NoValue, NoConvergence}` | `InvalidInputError`, `NoValueError`, `NoConvergenceError` |
| `e_function` | `EFunction` |
| `inv_e_function` | `InvEFunction` |
| `hubble_parameter` | `HubbleParameter` |
| `critical_density` | `CriticalDensity` |
| `dark_energy_density_scale` | `DarkEnergyDensityScale` |
| `dark_energy_w` | `DarkEnergyW` |
| `omega_curvature` | `OmegaCurvature` |
| `omega_dark_energy` | `OmegaDarkEnergy` |
| `omega_matter` | `OmegaMatter` |
| `omega_neutrino` | `OmegaNeutrino` |
| `omega_photon` | `OmegaPhoton` |
| `angular_diameter_distance` | `AngularDiameterDistance` |
| `comoving_distance` | `ComovingDistance` |
| `luminosity_distance` | `LuminosityDistance` |
| `angular_diameter_distance_between` | `AngularDiameterDistanceBetween` |
| `comoving_distance_between` | `ComovingDistanceBetween` |
| `hubble_distance` | `HubbleDistance` |
| `transverse_comoving_distance` | `TransverseComovingDistance` |
| `age` | `Age` |
| `hubble_time` | `HubbleTime` |
| `lookback_time` | `LookbackTime` |
| `comoving_kpc_per_arcmin` | `ComovingKpcPerArcmin` |
| `distance_modulus` | `DistanceModulus` |
| `proper_kpc_per_arcmin` | `ProperKpcPerArcmin` |
| `comoving_volume` | `ComovingVolume` |
| `differential_comoving_volume` | `DifferentialComovingVolume` |
| `redshift_at_comoving_distance` | `RedshiftAtComovingDistance` |
| `redshift_at_luminosity_distance` | `RedshiftAtLuminosityDistance` |
| `redshift_at_distance_modulus` | `RedshiftAtDistanceModulus` |
| `redshift_at_lookback_time` | `RedshiftAtLookbackTime` |
| `redshift_at_age` | `RedshiftAtAge` |
| `growth_factor` | `GrowthFactor` |
| `growth_rate` | `GrowthRate` |
| `particle_horizon` | `ParticleHorizon` |
| `sound_horizon` | `SoundHorizon` |
| `comoving_volume_between` | `ComovingVolumeBetween` |
| `transfer_eh98` | `TransferEH98` |
| `transfer_eh98_nowiggle` | `TransferEH98NoWiggle` |
| `power_spectrum_eh98` | `PowerSpectrumEH98` |
| `sigma8_from_amplitude` | `Sigma8FromAmplitude` |
| `amplitude_from_sigma8` | `AmplitudeFromSigma8` |
| `recombination_redshift_hs96` | `RecombinationRedshiftHS96` |
| `drag_redshift_eh98` | `DragRedshiftEH98` |

### Growth, horizons and structure functions

Redshifts and ratios have no unit. Distances are in Mpc, wave numbers `k` in h/Mpc, `tCMB` in K, and `h` is
H0/100. `omegaB` is the baryon density. The power spectrum has the unit Mpc^3 for an amplitude without unit.
Each function returns an `error`. `InvalidInputError` names the input that is not valid (a non-finite value, a
negative redshift, or a density outside its range). `NoValueError` means the result is not finite or the model
cannot give it.

- `GrowthFactor(c, z)`: growth of matter clumps at `z` compared with today. Fails for a model that is not a
  Lambda model with matter and no radiation. Example for a flat model with H0 = 70 and Omega_m = 0.3: z = 1
  gives `0.6118057533006067`.
- `GrowthRate(c, z)`: how fast the clumps grow at `z`. For the same model and z = 1 it gives
  `0.869285121185007`.
- `ParticleHorizon(c, z)`: distance light has gone since the start, in Mpc. For z = 1 it gives
  `10850.98271538097`.
- `SoundHorizon(c, omegaB0, z)`: distance a sound wave has gone, in Mpc. It needs photons in the model. For the
  model above, with no radiation, it returns `NoValueError` ("no value: the sound horizon requires photons").
- `ComovingVolumeBetween(c, z1, z2)`: comoving volume between two redshifts, in Mpc^3. For z from 0.5 to 1 it
  gives `1.2283913468145886e+11`.
- `TransferEH98(k, omegaM, omegaB, h, tCMB)`: baryonic transfer function. Example
  `TransferEH98(0.1, 0.3, 0.05, 0.7, 2.725)` gives `0.12866043773814398`. `k <= 0` gives `InvalidInputError`
  for `k`.
- `TransferEH98NoWiggle(k, omegaM, omegaB, h, tCMB)`: smooth form without the baryon wiggles. The same inputs
  give `0.13125706330829962`. `omegaB > omegaM` gives `InvalidInputError` for `omega_b`.
- `PowerSpectrumEH98(c, k, z, nS, amplitude, omegaB, tCMB)`: linear matter power. For k = 0.1, z = 0,
  nS = 0.96, amplitude 1e-9, omegaB 0.05 and tCMB 2.725 it gives `1.8150560853708083e-12`.
- `Sigma8FromAmplitude(c, nS, amplitude, omegaB, tCMB)`: sigma8 for an amplitude. With nS = 0.96 and amplitude
  2e-9 it gives `2.0652343451169074e-08`.
- `AmplitudeFromSigma8(c, nS, sigma8, omegaB, tCMB)`: the amplitude for a sigma8. With sigma8 = 0.8 it gives
  `3.0010366000675745e+06`.
- `RecombinationRedshiftHS96(baryonH2, matterH2)`: redshift of recombination. For 0.0224 and 0.143 it gives
  `1091.863591708621`.
- `DragRedshiftEH98(baryonH2, matterH2)`: redshift of the drag epoch. For the same inputs it gives
  `1020.7820881156161`.

Each function has a test in `go/rest_functions_test.go` that compares it with the reference files of
`tests/data/` at the tolerance of the Rust test, and one test of an invalid input.

### Halos, named parameter sets and observer conveniences

Masses are in solar masses, radii in kpc, speeds in km/s, potentials in km^2/s^2, densities in solar masses
per kpc^3 and times in Gyr. An overdensity is a multiple of the critical density. Each function returns an
`error`: `InvalidInputError` names the input that is not valid, `NoValueError` means the result is not finite or
the model cannot give it, and `NoConvergenceError` means a search found no bracket.

| Rust | Go | Result |
| --- | --- | --- |
| `virial_overdensity_bn98` | `VirialOverdensityBn98` | virial overdensity of a flat model with a cosmological constant |
| `halo_radius_kpc` | `HaloRadiusKpc` | radius of a halo of a given mass |
| `halo_mass_msun` | `HaloMassMsun` | mass inside a given radius |
| `nfw_density_msun_kpc3` | `NfwDensityMsunKpc3` | NFW density at a radius |
| `nfw_enclosed_mass_msun` | `NfwEnclosedMassMsun` | NFW mass inside a radius |
| `nfw_circular_velocity_km_s` | `NfwCircularVelocityKmS` | NFW circular speed |
| `nfw_potential_km2_s2` | `NfwPotentialKm2S2` | NFW potential (negative) |
| `nfw_convert_concentration` | `NfwConvertConcentration` | concentration at another overdensity |
| `halo_concentration` | `HaloConcentration` | concentration from a named relation |
| `halo_multiplicity` | `HaloMultiplicity` | multiplicity function from a named set |
| `proper_kpc_per_arcsec` | `ProperKpcPerArcsec` | proper size of one arcsecond |
| `lookback_time_between` | `LookbackTimeBetween` | time between two redshifts |
| `survey_comoving_volume` | `SurveyComovingVolume` | comoving volume of a survey of a given area |
| `luminosity_erg_s` | `LuminosityErgS` | luminosity from a flux |
| `flux_erg_s_cm2` | `FluxErgSCm2` | flux from a luminosity |
| `band_luminosity_erg_s` | `BandLuminosityErgS` | luminosity of a power-law source in the band |

The named sets are `CosmologySetKeys`, `LookupCosmologySet`, `CosmologyFromSet` and `MeasuredCosmologyFromSet`.
The relations are `ConcentrationRelationKeys`, `LookupConcentrationRelation`, `MultiplicitySetKeys` and
`LookupMultiplicitySet`. A `nil` radiation means no radiation. The plain call comes first:

```go
set, _ := cosmo.LookupCosmologySet("planck2018_ttteee_lowe_lensing")
c, _ := cosmo.CosmologyFromSet(set, nil)
r, _ := cosmo.HaloRadiusKpc(&c, 0.0, 1e12, 200.0)
v, _ := cosmo.NfwCircularVelocityKmS(1e12, r, 8.0, r)
s, _ := cosmo.ProperKpcPerArcsec(&c, 1.0)
```

<!-- expected output of go/halo_example_test.go -->

```text
radius = 211.634 kpc
speed at the radius = 142.557 km/s
scale = 8.24836 kpc per arcsec
```

Each function has a test in `go/halo_test.go` that compares it with `tests/data/halo.tsv` at the tolerance of
the Rust test, and one test of an invalid input.

## Errors

There are three error types and three sentinels: `InvalidInputError` with `ErrInvalidInput`, `NoValueError`
with `ErrNoValue`, and `NoConvergenceError` with `ErrNoConvergence`. Test the kind with `errors.Is` and read
the fields with `errors.As`. The texts are those of the Rust `Display`:

- `invalid input <name>: <reason>`
- `no value: <reason>`
- `no convergence: <reason>`

## Results and bits

The Go functions take the steps of the Rust code. But `math.Exp`, `math.Log1p`, `math.Pow`, `math.Sinh` and
the other transcendental functions of Go are not the libm algorithms, and Go computes the `float32` ones in
`float64`. So a Go result can differ from the Rust result in the last bits: the Go results are within the
fixture tolerances and are not bit-identical to the Rust results. The Go tests hold every result within the
`k * eps * scale` of each fixture row, the same bounds as the Rust tests.

The FMA rule: a product that feeds a sum is written `T(x*y) + z`, so no architecture fuses it into an FMA.

## Tests

The Go tests replay the fixture files of `tests/fixtures/`. The Go steps of `tools/gate.sh` are:

```text
go build ./...
go vet ./...
CGO_ENABLED=1 go test -race -count=1 ./...
```

The cross builds are for linux/arm64, darwin/arm64, windows/amd64, js/wasm and big-endian linux/s390x. Use
`GOOS` and `GOARCH` with `go build ./...` in `go/`.

## Example

The code of the example is in `go/example_test.go`. A Go test keeps this text equal to the code and to the
output of that file.

```go
c, err := cosmo.Flat(70.0, 0.3, cosmo.Lambda[float64](), cosmo.NewRadiation(2.725, 3.046))
if err != nil {
	panic(err)
}
for _, z := range []float64{1, 1100} {
	d, err := cosmo.LuminosityDistance(&c, z)
	if err != nil {
		panic(err)
	}
	fmt.Printf("z = %g: luminosity distance = %.10g Mpc\n", z, d)
}
```

```go
_, err := cosmo.Flat(-70.0, 0.3, cosmo.Lambda[float64](), cosmo.NoRadiation[float64]())
var bad *cosmo.InvalidInputError
fmt.Println(errors.Is(err, cosmo.ErrInvalidInput), errors.As(err, &bad))
fmt.Printf("input %q: %s\n", bad.Name, bad.Reason)
fmt.Println(err)

c, err := cosmo.Flat(70.0, 0.3, cosmo.Lambda[float64](), cosmo.NoRadiation[float64]())
if err != nil {
	fmt.Println(err)
}
_, err = cosmo.DistanceModulus(&c, 0)
fmt.Println(errors.Is(err, cosmo.ErrNoValue), err)
```

The output of the two parts, one after the other:

<!-- expected output of go/example_test.go -->

```text
z = 1: luminosity distance = 6607.052377 Mpc
z = 1100: luminosity distance = 14993244.72 Mpc
true true
input "h0": must be finite and greater than 0
invalid input h0: must be finite and greater than 0
true no value: the luminosity distance is not greater than 0
```

## Uncertainty

The plain calls above do not change: same signatures, same errors, same result bits. The `U` and `Propagate`
forms are additional functions. The `U` form takes a measured model and a measured redshift. Here the model is
exact and only `z` has a standard deviation, shown next to the plain call. The code is in
`go/uncertain_example_test.go`.

```go
c, err := cosmo.Flat(70.0, 0.3, cosmo.Lambda[float64](), cosmo.NoRadiation[float64]())
if err != nil {
	panic(err)
}
plain, err := cosmo.LuminosityDistance(&c, 1.0)
if err != nil {
	panic(err)
}
z, err := cosmo.NewMeasured(1.0, 0.01)
if err != nil {
	panic(err)
}
u, err := cosmo.LuminosityDistanceU(cosmo.ExactCosmology(c), z)
if err != nil {
	panic(err)
}
fmt.Printf("plain: %.6g Mpc\n", plain)
fmt.Printf("uncertain: %.6g +- %.3g Mpc\n", u.Value, u.StdDev)
fmt.Println(u.Value == plain)
```

```text
plain: 6607.66 Mpc
uncertain: 6607.66 +- 81.7 Mpc
true
```

The value of the uncertain call has the same bits as the plain call. The `Propagate` forms take the eight
coordinates, their standard deviations and an optional correlation matrix, and return the full gradient. The
Go tests replay every row of `tests/data/uncertain_reference.tsv` through them.

## cgo package

Import `ricemath.com/cosmo/cgo` as `cosmocgo`; first run `cargo build --release -p ricemath-cosmo-capi` at the repository root;
cgo and a C compiler link `target/release/libricemath_cosmo_capi.a` for exact Rust `float64` bits.
Models and errors come from `cosmo`; all wrappers return `(float64, error)` and own their C error detail.
With `CGO_ENABLED=0` only the package doc builds. Use pure Go by default and for `float32` or cross compilation; choose cgo when exact Rust `float64` bits justify the C build requirements.

Fixture replay covers 8,687 rows: 7,825/8,405 values have equal bits, plus 282 errors; both packages meet every bound.
One `go test -run '^$' -bench . -benchtime 1x ./cgo/` run from `go/` on an 11th Gen Intel Core i7-11850H, at z=1 for flat Lambda with radiation (illustrative single-iteration timings):

| Benchmark | ns/op |
|---|---:|
| `BenchmarkLuminosityDistanceGo` | 3,813 |
| `BenchmarkLuminosityDistanceCgo` | 21,846 |
| `BenchmarkAgeGo` | 4,701 |
| `BenchmarkAgeCgo` | 14,792 |

Not in this language: omega_matter_u, omega_matter_propagate, omega_dark_energy_u, omega_dark_energy_propagate, omega_photon_u, omega_photon_propagate, omega_neutrino_u, omega_neutrino_propagate, omega_curvature_u, omega_curvature_propagate, critical_density_u, critical_density_propagate, dark_energy_density_scale_u, dark_energy_density_scale_propagate, dark_energy_w_u, dark_energy_w_propagate, growth_factor_u, growth_factor_propagate, growth_rate_u, growth_rate_propagate, comoving_distance_u, comoving_distance_propagate, luminosity_distance_u, luminosity_distance_propagate, angular_diameter_distance_u, angular_diameter_distance_propagate, e_function_u, e_function_propagate, inv_e_function_u, inv_e_function_propagate, hubble_parameter_u, hubble_parameter_propagate, redshift_at_comoving_distance_u, redshift_at_comoving_distance_propagate, redshift_at_luminosity_distance_u, redshift_at_luminosity_distance_propagate, redshift_at_distance_modulus_u, redshift_at_distance_modulus_propagate, proper_kpc_per_arcmin_u, proper_kpc_per_arcmin_propagate, comoving_kpc_per_arcmin_u, comoving_kpc_per_arcmin_propagate, lookback_time_u, lookback_time_propagate, age_u, age_propagate, redshift_at_lookback_time_u, redshift_at_lookback_time_propagate, redshift_at_age_u, redshift_at_age_propagate, distance_modulus_u, distance_modulus_propagate, transfer_eh98_u, transfer_eh98_propagate, transfer_eh98_nowiggle_u, transfer_eh98_nowiggle_propagate, transverse_comoving_distance_u, transverse_comoving_distance_propagate, particle_horizon_u, particle_horizon_propagate, comoving_volume_u, comoving_volume_propagate, differential_comoving_volume_u, differential_comoving_volume_propagate., power_spectrum_eh98_u, power_spectrum_eh98_propagate, sigma8_from_amplitude_u, sigma8_from_amplitude_propagate, amplitude_from_sigma8_u, amplitude_from_sigma8_propagate, sound_horizon_u, sound_horizon_propagate, virial_overdensity_bn98, halo_radius_kpc, halo_mass_msun, nfw_density_msun_kpc3, nfw_enclosed_mass_msun, nfw_circular_velocity_km_s, nfw_potential_km2_s2, nfw_convert_concentration, halo_concentration, halo_multiplicity
