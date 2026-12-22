# ricemath-cosmo

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cosmo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-cosmo/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-cosmo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cosmo/blob/main/java/README.md) | [Ada (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-cosmo/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#vb)

## In plain words

`ricemath-cosmo` is a library that does the maths of the expanding universe. You give it a model of the universe and the redshift of a far object. It tells you how far away the object is, how old its light is and how big it looks. Astronomers use it to plan sky surveys and to read their measurements. Students use it to learn how the universe grows. For example, a galaxy has a redshift of 1. The library tells you that its luminosity distance is about 6600 Mpc for a flat model with a Hubble constant of 70 and a matter share of 0.3. The answers are the same on every computer.

## Words to know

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

## Expansion of the universe

### e_function

**In plain words:** Tells you how fast the universe expands at a redshift, compared with now. Use it when you need the expansion rate as a plain ratio.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A number with no unit. It is 1 at redshift 0 and grows with `z`.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It adds the matter, radiation, curvature and dark energy terms and takes the square root.

### inv_e_function

**In plain words:** Tells you the inverse of the expansion ratio at a redshift. Use it when you build your own distance or time integral.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A number with no unit. It is 1 at redshift 0 and falls with `z`.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It computes one divided by `e_function`.

### hubble_parameter

**In plain words:** Tells you how fast space expands at a redshift, in km/s for each Mpc of distance. Use it when you need the real expansion rate, not a ratio.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The Hubble parameter in km/s/Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the Hubble constant of the model by `e_function`.

## Density and dark energy

### omega_matter

**In plain words:** Tells you what share of the total density is matter at a redshift. Use it to see when matter ruled the universe.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the matter density of today to this redshift and divides by the total.

### omega_dark_energy

**In plain words:** Tells you what share of the total density is dark energy at a redshift. Use it to see when dark energy began to matter.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the dark energy density to this redshift and divides by the total.

### omega_photon

**In plain words:** Tells you what share of the total density is light from the cosmic microwave background at a redshift. Use it for the early universe.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit. It is 0 for a model with no radiation.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the photon density to this redshift and divides by the total.

### omega_neutrino

**In plain words:** Tells you what share of the total density is neutrinos at a redshift. Neutrinos are very light particles. Use it for the early universe.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit. It is 0 for a model with no radiation.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the neutrino density to this redshift and divides by the total.

### omega_curvature

**In plain words:** Tells you what share of the total density comes from the bend of space at a redshift. It is 0 for a flat universe.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit. It is above 0 for an open model and below 0 for a closed model.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the curvature term to this redshift and divides by the total.

### critical_density

**In plain words:** Tells you how much mass in each cubic metre makes the universe exactly flat, at a redshift. Use it to turn density fractions into real densities.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The critical density in kg/m^3.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It computes three times the square of the Hubble parameter, divided by eight pi times the gravity constant.

### dark_energy_density_scale

**In plain words:** Tells you how much the dark energy density changed since today, at a redshift. Use it to compare dark energy models.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A number with no unit. It is 1 at redshift 0, and always 1 for a cosmological constant.

**It fails when:** `z` is not finite or is below 0. Or the result does not fit in the number type.

**Method:** It uses the closed formula of the dark energy model of `c`.

### dark_energy_w

**In plain words:** Tells you the pressure ratio of dark energy at a redshift. This ratio is called `w`. Use it to see how a dark energy model changes with time.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The value of `w`, with no unit. It is -1 for a cosmological constant.

**It fails when:** `z` is not finite or is below 0.

**Method:** It evaluates the `w` rule of the dark energy model of `c`.

## Distances

### hubble_distance

**In plain words:** Tells you the basic length scale of the model: the speed of light divided by the Hubble constant. Use it as a quick scale for distances.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.

**Result:** The Hubble distance in Mpc.

**It fails when:** It does not fail. The model is checked when you make it.

**Method:** It divides the speed of light by the Hubble constant.

### comoving_distance

**In plain words:** Tells you how far away an object is today, along the line of sight, when you know its redshift. Use it for maps of galaxies.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The comoving distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It integrates the inverse expansion ratio from redshift 0 to `z` with a fixed Gauss rule.

### transverse_comoving_distance

**In plain words:** Tells you the distance to use to convert an angle on the sky into a length across the line of sight, today. It differs from the line-of-sight distance only in a curved universe.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The transverse comoving distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It takes the comoving distance and bends it by the curvature of the model.

### luminosity_distance

**In plain words:** Tells you the distance that links how bright an object looks to how bright it really is. Use it for supernovae and other standard candles.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The luminosity distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the transverse comoving distance by one plus `z`.

### angular_diameter_distance

**In plain words:** Tells you the distance that links the size of an object to the angle it covers in the sky. Use it to find the real size of a galaxy or a cluster.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The angular diameter distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It divides the transverse comoving distance by one plus `z`.

### comoving_distance_between

**In plain words:** Tells you how far apart two objects are along the line of sight, when you know both redshifts.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z1` and `z2`: two redshifts, no unit. Both finite and at least 0. `z2` must be at least `z1`.

**Result:** The comoving distance between the two redshifts in Mpc.

**It fails when:** `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It integrates the inverse expansion ratio from `z1` to `z2`.

### angular_diameter_distance_between

**In plain words:** Tells you the distance that links size and angle for an object at `z2` seen from an observer at `z1`. Use it for gravitational lenses.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z1` and `z2`: two redshifts, no unit. Both finite and at least 0. `z2` must be at least `z1`.

**Result:** The angular diameter distance in Mpc.

**It fails when:** `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It bends the comoving distance between the two redshifts by the curvature and divides by one plus `z2`.

### distance_modulus

**In plain words:** Tells you the difference between how bright an object looks and how bright it really is, in magnitudes. Use it to compare supernova data with a model.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The distance modulus in magnitudes.

**It fails when:** `z` is not finite or is below 0. Or the luminosity distance is 0, which happens at `z` = 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It takes five times the base-10 logarithm of the luminosity distance in Mpc and adds 25.

### proper_kpc_per_arcmin

**In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object was when its light left. Use it to turn an angle on an image into a real size.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A length in kpc for each arcminute, at the time of emission.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the angular diameter distance by the angle of one arcminute.

### comoving_kpc_per_arcmin

**In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, measured as today. Use it for maps in comoving units.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A length in comoving kpc for each arcminute.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the transverse comoving distance by the angle of one arcminute.

## Volumes

### comoving_volume

**In plain words:** Tells you how much space lies inside a shell around us, up to a redshift, over the whole sky. Use it to count how many galaxies a survey can hold.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The comoving volume in Mpc^3.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It uses the volume of a sphere in flat space and the curved-space form for an open or closed model.

### differential_comoving_volume

**In plain words:** Tells you how much space lies in a thin slice of redshift, in one patch of sky. Use it to predict how many objects a survey sees at each redshift.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The volume in Mpc^3 for each unit of redshift and each steradian (a steradian is a unit of sky area).

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the square of the transverse distance by the Hubble distance and the inverse expansion ratio.

## Times

### hubble_time

**In plain words:** Tells you the basic time scale of the model: one divided by the Hubble constant. It is about the age of the universe.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.

**Result:** The Hubble time in Gyr (one Gyr is one billion years).

**It fails when:** It does not fail. The model is checked when you make it.

**Method:** It divides a fixed constant by the Hubble constant.

### lookback_time

**In plain words:** Tells you how long ago the light of an object left it, when you know its redshift. Use it to say how old the light is.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The lookback time in Gyr.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It integrates the time step of the expansion from redshift 0 to `z`.

### age

**In plain words:** Tells you how old the universe was when the light of an object left it. Use it to date events in the history of the universe.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The age in Gyr.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It integrates the time step of the expansion from redshift `z` to the earliest time.

## Redshift from a measured value

### redshift_at_comoving_distance

**In plain words:** Tells you the redshift of an object, when you know its comoving distance. Use it to turn a map position into a redshift.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `value`: the comoving distance in Mpc. Finite and at least 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It searches for the redshift with a bracket and bisection on `comoving_distance`.

### redshift_at_luminosity_distance

**In plain words:** Tells you the redshift of an object, when you know its luminosity distance. Use it when you measure how bright a standard candle is.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `value`: the luminosity distance in Mpc. Finite and at least 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It searches for the redshift with a bracket and bisection on `luminosity_distance`.

### redshift_at_distance_modulus

**In plain words:** Tells you the redshift of an object, when you know its distance modulus. Use it for supernova magnitudes.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `value`: the distance modulus in magnitudes. Finite.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite, or the distance it gives is not a finite number, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It turns the modulus into a luminosity distance and searches for the redshift.

### redshift_at_lookback_time

**In plain words:** Tells you the redshift of an object, when you know how long ago its light left. Use it to turn a time into a redshift.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `value`: the lookback time in Gyr. Finite and at least 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It searches for the redshift with a bracket and bisection on `lookback_time`.

### redshift_at_age

**In plain words:** Tells you the redshift at which the universe had a given age. Use it to ask what redshift matches a time after the start.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `value`: the age in Gyr. Finite and above 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is not above 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It searches for the redshift with a bracket and bisection on `age`.

### transfer_eh98

**In plain words:** Tells you how early pressure and gravity changed the strength of matter clumping across scales, including baryon oscillations.

**Inputs:** `k` in h/Mpc, finite and at least 0; density fractions `omega_m > 0`
and `0 < omega_b <= omega_m`; `h > 0`, dimensionless; `t_cmb > 0` in K.
All inputs must be finite. Call through `ricemath_cosmo::transfer_eh98`.

**Result:** A dimensionless transfer function, tending to 1 at small `k`.

**It fails when:** an input is outside its range or the result is not finite.

**Method:** The baryonic and cold dark matter fits of Eisenstein and Hu (1998),
including the sound horizon and Silk damping.

```rust
use ricemath_cosmo::transfer_eh98::transfer_eh98;
let t = transfer_eh98(0.1_f64, 0.3, 0.05, 0.7, 2.725).unwrap();
assert!(t > 0.0 && t < 1.0);
```

### transfer_eh98_nowiggle

**In plain words:** Tells you the smooth change in matter clumping across scales, with the baryon oscillations removed.

**Inputs:** The same as `transfer_eh98`, with zero baryon density also allowed.
Call through `ricemath_cosmo::transfer_eh98`.

**Result:** A dimensionless smooth transfer function, tending to 1 at small `k`.

**It fails when:** an input is outside its range or the result is not finite.

**Method:** The effective shape parameter and smooth fit of Eisenstein and Hu (1998).

```rust
use ricemath_cosmo::transfer_eh98::transfer_eh98_nowiggle;
let t = transfer_eh98_nowiggle(0.1_f64, 0.3, 0.05, 0.7, 2.725).unwrap();
assert!(t > 0.0 && t < 1.0);
```

### power_spectrum_eh98

**In plain words:** Tells you how strongly matter clumps at a given size scale and redshift. Use it to compare a model with galaxy surveys.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `k`: the wave number in h/Mpc. Finite and at least 0.
- `z`: the redshift, no unit. Finite and at least 0.
- `n_s`: the spectral index, no unit. Finite.
- `amplitude`: the amplitude in (Mpc/h)^(3 + n_s). At least 0.
- `omega_b`: the baryon density fraction, no unit. Above 0 and at most `om0`.
- `t_cmb`: the temperature of the background light in kelvin. Above 0.

**Result:** The linear matter power spectrum in (Mpc/h)^3.

**It fails when:** an input is outside its range, the model has no growth factor, or the result is not finite.

**Method:** It multiplies the amplitude, `k` to the power `n_s`, the square of the transfer function of Eisenstein and Hu (1998) and the square of the growth factor.

### sigma8_from_amplitude

**In plain words:** Tells you how lumpy matter is inside spheres of 8 Mpc/h, for a given amplitude. Use it to check the amplitude against the usual sigma8 number.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `n_s`: the spectral index, no unit. Finite.
- `amplitude`: the amplitude in (Mpc/h)^(3 + n_s). At least 0.
- `omega_b`: the baryon density fraction, no unit. Above 0 and at most `om0`.
- `t_cmb`: the temperature of the background light in kelvin. Above 0.

**Result:** sigma8, no unit.

**It fails when:** an input is outside its range, or the integral does not converge or is not finite.

**Method:** It integrates the power spectrum with a top-hat window of radius 8 Mpc/h
over k in [1e-5, 30] h/Mpc. Omitted tails are not bounded for arbitrary spectral indices.

### amplitude_from_sigma8

**In plain words:** Tells you which amplitude gives a chosen sigma8. Use it to fix the size of the power spectrum from a measured sigma8.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `n_s`: the spectral index, no unit. Finite.
- `sigma8`: the target sigma8, no unit. Above 0.
- `omega_b`: the baryon density fraction, no unit. Above 0 and at most `om0`.
- `t_cmb`: the temperature of the background light in kelvin. Above 0.

**Result:** The amplitude in (Mpc/h)^(3 + n_s).

**It fails when:** an input is outside its range, or the integral does not converge or is not positive.

**Method:** It computes the variance for amplitude 1 and scales it to the target sigma8.

## Make a model

Every function above needs a model of the universe. Make it with these functions.

### Cosmology::flat

**In plain words:** Makes a model of a flat universe. Use it first, before any other function. You give the expansion rate and the matter share, and it works out the dark energy share.

**Inputs:**
- `h0`: the Hubble constant in km/s/Mpc. Finite and above 0.
- `om0`: the matter share of the density today, no unit. Finite and at least 0. With the radiation share it must be at most 1.
- `dark_energy`: `DarkEnergy::Lambda`, `DarkEnergy::ConstantW` or the `w0` and `wa` form. `w`, `w0` and `wa` are finite.
- `radiation`: `Radiation::new(t_cmb0, n_eff)` or `Radiation::NONE`. `t_cmb0` is in K and `n_eff` is a count. Both finite and at least 0.

**Result:** A checked `Cosmology`.

**It fails when:** An input is outside its range, or `om0` plus the radiation share is above 1, or the radiation density does not fit in the number type.

**Method:** It checks each input and sets the dark energy share to one minus the other shares.

### Cosmology::new

**In plain words:** Makes a model of an open, closed or flat universe. Use it when you want to give the dark energy share yourself.

**Inputs:**
- `h0`: the Hubble constant in km/s/Mpc. Finite and above 0.
- `om0` and `ode0`: the matter and dark energy shares today, no unit. Finite and at least 0.
- `dark_energy` and `radiation`: as in `Cosmology::flat`.

**Result:** A checked `Cosmology`. Its curvature share is one minus all other shares.

**It fails when:** An input is outside its range, or the radiation density does not fit in the number type.

**Method:** It checks each input and derives the curvature share.

### Radiation::new

**In plain words:** Packs the light and neutrino settings of a model. Use it as the last input of `Cosmology::flat` or `Cosmology::new`.

**Inputs:**
- `t_cmb0`: the temperature of the cosmic microwave background today, in K. Use 2.725 for our universe.
- `n_eff`: the number of neutrino kinds, no unit. Use 3.046 for our universe.

**Result:** A `Radiation` value.

**It fails when:** It does not fail. `Cosmology::flat` and `Cosmology::new` check the values.

**Method:** It stores the two numbers.


## Recombination and baryon drag (Rust)

### recombination_redshift_hs96

**In plain words:** Estimates when the oldest freely travelling light was last scattered.

**Inputs:** Unitless physical densities `baryon_h2 = Omega_b h^2` and
`matter_h2 = Omega_m h^2`, where `h = H0 / (100 km/s/Mpc)`. The inclusive ranges
are [0.0025, 0.25] for baryons and [0.025, 0.64] for total matter. Baryons must
not exceed total matter. Bounds are rounded to the caller's float type.

**Result:** A unitless last-scattering redshift.

**It fails when:** Either input is nonfinite or outside its range, or baryons
exceed total matter. The function returns `Error::InvalidInput`.

**Method:** Evaluates Hu and Sugiyama equation (E–1) under the fixed recombination
assumptions listed below.

```rust
use ricemath_cosmo::recombination::recombination_redshift_hs96;
let z = recombination_redshift_hs96(0.0224_f64, 0.143)?;
assert!(z > 1000.0 && z < 1200.0);
# Ok::<(), ricemath_cosmo::Error>(())
```

### drag_redshift_eh98

**In plain words:** Estimates when matter stops being dragged along by light.

**Inputs:** The same unitless physical densities. The inclusive baryon range is
[0.0025, 0.25], the total matter range is [0.025, 0.25], and baryons must not
exceed total matter. Bounds are rounded to the caller's float type.

**Result:** A unitless baryon-drag redshift.

**It fails when:** Either input is nonfinite or outside its range, or baryons
exceed total matter. The function returns `Error::InvalidInput`.

**Method:** Evaluates Eisenstein and Hu equation (4), including their 1291
normalization. The conservative API range intersects the HS96 range with EH98's
transfer-function matter range; it is not a separate drag accuracy claim from
that paper.

```rust
use ricemath_cosmo::recombination::drag_redshift_eh98;
let z = drag_redshift_eh98(0.0224_f32, 0.143)?;
assert!(z > 900.0 && z < 1100.0);
# Ok::<(), ricemath_cosmo::Error>(())
```

Both fits use the standard recombination assumptions of the sources, including
HS96's fixed CMB temperature 2.726 K, neutrino radiation fraction 0.405 and helium
mass fraction about 0.23. They have no integration options. Numeric agreement
with the fit is distinct from physical accuracy. These functions are currently
available in Rust; other language bindings are separate tasks.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
