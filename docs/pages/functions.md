# ricemath-cosmo

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cosmo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-cosmo/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-cosmo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cosmo/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cosmo/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cosmo/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cosmo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cosmo/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cosmo/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cosmo/blob/main/vb/README.md)

## In plain words

`ricemath-cosmo` is a library that does the arithmetic of the [expanding universe](https://en.wikipedia.org/wiki/Expansion_of_the_universe). You give it a model of the universe and the [redshift](https://en.wikipedia.org/wiki/Redshift) of a far object, and it gives you back distances, times, volumes and densities.

**What you can do with it:**

- Find how far away a galaxy is. Use [comoving_distance](#comoving_distance), [luminosity_distance](#luminosity_distance) or [angular_diameter_distance](#angular_diameter_distance).
- Find how old the light of an object is, and how old the universe was when the light left. Use [lookback_time](#lookback_time) and [age](#age).
- Turn a measured brightness into a redshift. Use [redshift_at_distance_modulus](#redshift_at_distance_modulus), or [redshift_at_luminosity_distance](#redshift_at_luminosity_distance).
- Turn an angle on a telescope image into a real size. Use [proper_kpc_per_arcmin](#proper_kpc_per_arcmin).
- Find how much space a sky survey covers. Use [comoving_volume](#comoving_volume) and [differential_comoving_volume](#differential_comoving_volume).
- Follow what the universe is made of as time goes on. Use [omega_matter](#omega_matter), [omega_dark_energy](#omega_dark_energy) and [critical_density](#critical_density).
- Estimate how strongly matter clumps at each size scale. Use [power_spectrum_eh98](#power_spectrum_eh98) and [amplitude_from_sigma8](#amplitude_from_sigma8).
- Estimate the redshift of the oldest light that travels freely. Use [recombination_redshift_hs96](#recombination_redshift_hs96).

**Who uses it:**

- Observational astronomers plan a sky survey. They count how many galaxies fit in each slice of redshift with [differential_comoving_volume](#differential_comoving_volume).
- Supernova researchers compare the measured brightness of exploding stars with a model. They use [distance_modulus](#distance_modulus).
- Gravitational lensing researchers find the size of a lens system. They use [angular_diameter_distance_between](#angular_diameter_distance_between).
- Theorists and students test how a change in the dark energy changes ages and distances. They use [dark_energy_w](#dark_energy_w) with the distance and time functions.
- Researchers of the large-scale structure of the universe compare a model with galaxy surveys. They use [power_spectrum_eh98](#power_spectrum_eh98).

**Main topics:**

- [Expansion of the universe](https://en.wikipedia.org/wiki/Expansion_of_the_universe): space itself grows, so far galaxies move away. The [Hubble constant](https://en.wikipedia.org/wiki/Hubble%27s_law) gives the rate today.
- [Redshift](https://en.wikipedia.org/wiki/Redshift): the light of a far object is stretched on its way to us. The stretch tells us how far and how old the object is.
- [Friedmann equations](https://en.wikipedia.org/wiki/Friedmann_equations): the rules that link the expansion rate to what the universe contains. The function [e_function](#e_function) is their result.
- [Distance measures in cosmology](https://en.wikipedia.org/wiki/Distance_measures_(cosmology)): there is no single distance in an expanding universe. The library gives the comoving, luminosity and angular diameter distances.
- [Dark energy](https://en.wikipedia.org/wiki/Dark_energy) and the [cosmological constant](https://en.wikipedia.org/wiki/Cosmological_constant): the unknown effect that speeds up the expansion. The library supports three models of it.
- [Lookback time](https://en.wikipedia.org/wiki/Lookback_time) and the [age of the universe](https://en.wikipedia.org/wiki/Age_of_the_universe): how long ago an event happened, and how old the universe was then.
- [Cosmic microwave background](https://en.wikipedia.org/wiki/Cosmic_microwave_background) and [recombination](https://en.wikipedia.org/wiki/Recombination_(cosmology)): the oldest light, and the time when it began to travel freely.
- [Matter power spectrum](https://en.wikipedia.org/wiki/Matter_power_spectrum) and [baryon acoustic oscillations](https://en.wikipedia.org/wiki/Baryon_acoustic_oscillations): how matter clumps at different size scales, and the ripples that early sound waves left in it.
- [Numerical integration](https://en.wikipedia.org/wiki/Numerical_integration): the library finds each distance and time as an area under a curve, with [Gauss-Legendre quadrature](https://en.wikipedia.org/wiki/Gauss%E2%80%93Legendre_quadrature).

**A small example.** A galaxy has a redshift of 1. The model is a flat universe with a Hubble constant of 70, a matter share of 0.3 and the radiation of our universe. The luminosity distance is about 6607 <abbr title="megaparsec, a length of about 3.26 million light-years">Mpc</abbr>.

```rust
use ricemath_cosmo::{Cosmology, DarkEnergy, Radiation, luminosity_distance};
let c = Cosmology::flat(70.0_f64, 0.3, DarkEnergy::Lambda, Radiation::new(2.725, 3.046)).unwrap();
let d = luminosity_distance(&c, 1.0).unwrap();
assert!(d > 6600.0 && d < 6610.0); // about 6607 Mpc
```

The answers are the same on every computer. The library takes all its maths from `libm`, so the bits of a result do not change from one platform to the next.

## Words to know

- **[Redshift](https://en.wikipedia.org/wiki/Redshift) (`z`)**: A number that tells how much the light of an object is stretched. A larger redshift means a farther and older object.
- **[Cosmology](https://en.wikipedia.org/wiki/Physical_cosmology) model**: The set of numbers that describes the universe: its expansion rate, what it holds and how space bends. The library keeps it in a `Cosmology` value.
- **[Hubble constant](https://en.wikipedia.org/wiki/Hubble%27s_law) (`h0`)**: The expansion rate of the universe today, in km/s for each Mpc of distance.
- **[Mpc](https://en.wikipedia.org/wiki/Parsec)**: A megaparsec. It is a length of about 3.26 million light-years.
- **Gyr**: A gigayear. It is one billion years (<abbr title="a year of exactly 365.25 days">Julian years</abbr> in this library).
- **[Matter share](https://en.wikipedia.org/wiki/Density_parameter) (`om0`)**: The part of the total density of the universe that is matter.
- **[Dark energy](https://en.wikipedia.org/wiki/Dark_energy)**: The unknown thing that makes the expansion faster. The model `Lambda` keeps it constant.
- **[`w`](https://en.wikipedia.org/wiki/Equation_of_state_(cosmology))**: The ratio of pressure to density of dark energy. It is -1 for a constant dark energy.
- **[Flat universe](https://en.wikipedia.org/wiki/Shape_of_the_universe)**: A universe where space is not bent. Parallel lines stay parallel.
- **[Curvature](https://en.wikipedia.org/wiki/Shape_of_the_universe)**: How much space bends. It is above 0 for an open universe and below 0 for a closed universe.
- **[Scale factor](https://en.wikipedia.org/wiki/Scale_factor_(cosmology)) (`a`)**: The size of the universe compared with today. It is `1 / (1 + z)`.
- **[Density parameter](https://en.wikipedia.org/wiki/Density_parameter)**: The density of one thing (matter, dark energy, light, neutrinos or curvature) divided by the critical density.
- **[Critical density](https://en.wikipedia.org/wiki/Friedmann_equations#Density_parameter)**: The density that makes the universe exactly flat.
- **[Comoving distance](https://en.wikipedia.org/wiki/Comoving_and_proper_distances)**: A distance measured as if the expansion of the universe stopped today.
- **[Luminosity distance](https://en.wikipedia.org/wiki/Luminosity_distance)**: The distance that you get from how bright an object looks.
- **[Angular diameter distance](https://en.wikipedia.org/wiki/Angular_diameter_distance)**: The distance that you get from how large an object looks.
- **[Distance modulus](https://en.wikipedia.org/wiki/Distance_modulus)**: The difference between how bright an object looks and how bright it is, in [magnitudes](https://en.wikipedia.org/wiki/Magnitude_(astronomy)).
- **[Standard candle](https://en.wikipedia.org/wiki/Standard_candle)**: An object whose true brightness is known, such as a [type Ia supernova](https://en.wikipedia.org/wiki/Type_Ia_supernova).
- **[Lookback time](https://en.wikipedia.org/wiki/Lookback_time)**: How long ago the light of an object left it.
- **[Cosmic microwave background](https://en.wikipedia.org/wiki/Cosmic_microwave_background)**: The oldest light of the universe. It comes from all directions.
- **[Neutrino](https://en.wikipedia.org/wiki/Neutrino)**: A particle with almost no mass. This library treats it as massless.
- **[Steradian](https://en.wikipedia.org/wiki/Steradian)**: The unit of area on the sky. The whole sky is 4 pi steradians.
- **[Arcminute](https://en.wikipedia.org/wiki/Minute_and_second_of_arc)**: One 60th of a degree of angle.
- **[Baryon](https://en.wikipedia.org/wiki/Baryon)**: Ordinary matter, such as protons and neutrons.
- **[Recombination](https://en.wikipedia.org/wiki/Recombination_(cosmology))**: The time when the universe cooled enough for atoms to form, so that light could travel freely.
- **[Power spectrum](https://en.wikipedia.org/wiki/Matter_power_spectrum)**: How strongly matter clumps at each size scale. A small wave number `k` means a large scale.
- **<abbr title="the factor by which the early universe changed the clumping of matter at each size scale">Transfer function</abbr>**: The factor that shows how the early universe changed the clumping at each scale.
- **[Baryon acoustic oscillations](https://en.wikipedia.org/wiki/Baryon_acoustic_oscillations)**: Ripples in the clumping of matter. Sound waves of the early universe made them.
- **<abbr title="the root-mean-square size of the clumping of matter inside spheres of radius 8 Mpc/h today">`sigma8`</abbr>**: How lumpy matter is inside spheres of 8 Mpc/h. Astronomers use it to set the size of the power spectrum.
- **[Quadrature](https://en.wikipedia.org/wiki/Numerical_integration)**: A way to find an integral (an area under a curve) with a computer.

## Exact numbers

A number that a formula contains is exact: an integer, a fraction of two integers such as 1/2, 4/405 or 743/336, a number that a standard defines, or a mathematical constant. The library never writes it as rounded decimal text and rounds it to the float type one time only. For the new functions (named parameter sets, halo functions, settings and config text) a check in the gate stops a rounded decimal text in the source. A number that a paper measured or fitted is not exact: the source prints it, and the library cites it. A result can differ in the last bit from an older version where the old code rounded more than one time.

## How the parts fit together

![A flow map: you make a model first; the model feeds expansion, density and structure functions; expansion feeds distances and times; distances and times feed scales, volumes and the redshift solvers.](../images/map-of-the-functions.svg)

- **Make a model first.** Call [Radiation::new](#radiationnew), then [Cosmology::flat](#cosmologyflat) or [Cosmology::new](#cosmologynew). Every other function takes the model it returns. Use `Cosmology::flat` when you want a flat universe. Use `Cosmology::new` when you want to give the dark energy share yourself and let space bend.
- **Expansion** ([e_function](#e_function), [inv_e_function](#inv_e_function), [hubble_parameter](#hubble_parameter)) is the base of the rest. The distance and time functions integrate `1 / E(z)`.
- **Density** ([omega_matter](#omega_matter) and its siblings, [critical_density](#critical_density), [dark_energy_density_scale](#dark_energy_density_scale), [dark_energy_w](#dark_energy_w)) tells you what fills the universe at a redshift. These functions stand on their own.
- **Distances** start with [hubble_distance](#hubble_distance) and [comoving_distance](#comoving_distance). Then [transverse_comoving_distance](#transverse_comoving_distance) adds the bend of space. [luminosity_distance](#luminosity_distance) and [angular_diameter_distance](#angular_diameter_distance) multiply or divide that by `1 + z`. The two `_between` functions do the same for a pair of redshifts.
- **Times** are [hubble_time](#hubble_time), [lookback_time](#lookback_time) and [age](#age). Use `lookback_time` for the time since the light left. Use `age` for the age of the universe at that moment.
- **Scales and volumes** build on the distances: [distance_modulus](#distance_modulus), [proper_kpc_per_arcmin](#proper_kpc_per_arcmin), [comoving_kpc_per_arcmin](#comoving_kpc_per_arcmin), [comoving_volume](#comoving_volume) and [differential_comoving_volume](#differential_comoving_volume).
- **Back to redshift** is the reverse trip. The five `redshift_at_...` functions take a measured distance, modulus, time or age and search for the redshift. Each one calls the matching forward function many times.
- **Structure** ([transfer_eh98](#transfer_eh98), [power_spectrum_eh98](#power_spectrum_eh98), [sigma8_from_amplitude](#sigma8_from_amplitude), [amplitude_from_sigma8](#amplitude_from_sigma8)) needs a few extra inputs, such as the baryon share and the temperature of the background light. [recombination_redshift_hs96](#recombination_redshift_hs96) and [drag_redshift_eh98](#drag_redshift_eh98) need only two densities and no model.
- **Which one to use instead of which.** Use [luminosity_distance](#luminosity_distance) for brightness and [angular_diameter_distance](#angular_diameter_distance) for size. Use [hubble_parameter](#hubble_parameter) for the rate in km/s/Mpc and [e_function](#e_function) for the plain ratio. Use [lookback_time](#lookback_time) for a time since now and [age](#age) for a time since the start.

## Expansion of the universe

### e_function

**In plain words:** Tells you how fast the universe expands at a redshift, compared with now. Use it when you need the expansion rate as a plain ratio.

**More detail:** `E(z)` is the expansion rate at redshift `z` divided by the rate today, so `E(0) = 1`. The [Friedmann equations](https://en.wikipedia.org/wiki/Friedmann_equations) give its square as a sum: radiation times `(1+z)^4`, matter times `(1+z)^3`, curvature times `(1+z)^2`, and the dark energy term. For example, a flat model with a matter share of 0.25, no radiation and a cosmological constant gives `E(1)` equal to the square root of 2.75. The code uses a rewritten form, so a very large `z` does not overflow before the result does. Tests cover `z` up to 1e10 for `f64` and 1e9 for `f32`.

**How it fits:** Call [inv_e_function](#inv_e_function) for the reciprocal and [hubble_parameter](#hubble_parameter) for the rate in km/s/Mpc. The distance and time functions call this function inside their integrals.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A number with no unit. It is 1 at redshift 0 and grows with `z`.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It adds the matter, radiation, curvature and dark energy terms and takes the square root.

**Sources:** Hogg (1999), see-also, locator: Eq. (14), Sect. 4, p. 4; read directly. Method: docs/methods/hubble.md#e_function.

**Uncertain form:** `e_function_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `e_function_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z >= 0, finite; E(z)^2 > 0 at the redshift, else NoValue, when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

### inv_e_function

**In plain words:** Tells you the inverse of the expansion ratio at a redshift. Use it when you build your own distance or time integral.

**More detail:** This is `1 / E(z)`. It is the quantity that you integrate to get a [comoving distance](https://en.wikipedia.org/wiki/Comoving_and_proper_distances) or a time, so it is the heart of [comoving_distance](#comoving_distance). Its value is 1 at redshift 0 and gets smaller as the universe was faster in the past. A result so small that it underflows gives 0 and not an error.

**How it fits:** Use [e_function](#e_function) when you need `E(z)` itself. Use this function when you write your own integral for a distance or a time.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A number with no unit. It is 1 at redshift 0 and falls with `z`.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It computes one divided by `e_function`.

**Sources:** Hogg (1999), see-also, locator: Eq. (14), Sect. 4, p. 4 (the integrand 1/E of Eq. (15)); read directly. Method: docs/methods/hubble.md#inv_e_function.

**Uncertain form:** `inv_e_function_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `inv_e_function_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z >= 0, finite; E(z)^2 > 0 at the redshift, else NoValue, when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

### hubble_parameter

**In plain words:** Tells you how fast space expands at a redshift, in km/s for each Mpc of distance. Use it when you need the real expansion rate, not a ratio.

**More detail:** The [Hubble parameter](https://en.wikipedia.org/wiki/Hubble%27s_law) `H(z)` is the speed at which space grows, for each megaparsec of distance, at redshift `z`. The library computes it as `H0 E(z)`. For a flat model with `h0` = 70 and a matter share of 0.3 (no radiation), `H(1)` is about 123.2 km/s/Mpc, so space grew about 1.76 times faster at redshift 1 than it does today.

**How it fits:** It multiplies the Hubble constant by [e_function](#e_function). Use [critical_density](#critical_density) to turn it into a density, and [hubble_time](#hubble_time) for the matching time scale.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The Hubble parameter in km/s/Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the Hubble constant of the model by `e_function`.

**Sources:**  Method: docs/methods/hubble.md#hubble_parameter.

**Uncertain form:** `hubble_parameter_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `hubble_parameter_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z >= 0, finite; E(z)^2 > 0 at the redshift, else NoValue, when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

## Density and dark energy

### omega_matter

**In plain words:** Tells you what share of the total density is matter at a redshift. Use it to see when matter ruled the universe.

**More detail:** A [density parameter](https://en.wikipedia.org/wiki/Density_parameter) is a density divided by the [critical density](https://en.wikipedia.org/wiki/Friedmann_equations) at the same redshift, so it is a share between 0 and 1 for matter, dark energy and radiation. This function gives the matter share. The share at redshift 1 is larger than today, because matter thins out as `(1+z)^3` while a cosmological constant does not thin out. For a flat model with a matter share of 0.3 today (no radiation), the share at redshift 1 is about 0.774.

**How it fits:** Compare it with [omega_dark_energy](#omega_dark_energy), [omega_photon](#omega_photon) and [omega_neutrino](#omega_neutrino). Use [critical_density](#critical_density) to turn a share into kg/m^3.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the matter density of today to this redshift and divides by the total.

**Sources:** Hogg (1999), see-also, locator: Eq. (5), Sect. 2, p. 2; read directly. Method: docs/methods/density.md#omega_matter.

**Uncertain form:** `omega_matter_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `omega_matter_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z >= 0, finite, when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

### omega_dark_energy

**In plain words:** Tells you what share of the total density is dark energy at a redshift. Use it to see when dark energy began to matter.

**More detail:** This is the share of the critical density that [dark energy](https://en.wikipedia.org/wiki/Dark_energy) holds at redshift `z`. It is 0 when the model has no dark energy. For a flat model with a matter share of 0.3 today (no radiation), the share is 0.7 today and about 0.226 at redshift 1. The share grows with time as matter thins out and the dark energy density stays almost fixed.

**How it fits:** Use [dark_energy_density_scale](#dark_energy_density_scale) for the change of the density itself and [dark_energy_w](#dark_energy_w) for the pressure ratio. See [omega_matter](#omega_matter) for the matter share.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the dark energy density to this redshift and divides by the total.

**Sources:** Hogg (1999), see-also, locator: Eq. (6), Sect. 2, p. 2; read directly. Method: docs/methods/density.md#omega_dark_energy.

**Uncertain form:** `omega_dark_energy_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `omega_dark_energy_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z >= 0, finite, when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

### omega_photon

**In plain words:** Tells you what share of the total density is light from the cosmic microwave background at a redshift. Use it for the early universe.

**More detail:** This is the share of the critical density that light holds: the photons of the [cosmic microwave background](https://en.wikipedia.org/wiki/Cosmic_microwave_background). It follows the temperature that you gave to `Radiation::new`. It is 0 for a model with no radiation. The photon density grows as `(1+z)^4` into the past, faster than the matter density, which grows as `(1+z)^3`. So light matters more at high redshift.

**How it fits:** See [omega_neutrino](#omega_neutrino) for the neutrino share. The two shares together make the radiation of the model, which you set with [Radiation::new](#radiationnew).

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit. It is 0 for a model with no radiation.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the photon density to this redshift and divides by the total.

**Sources:** Hogg (1999), see-also, locator: missing; not read. Method: docs/methods/density.md#omega_photon.

**Uncertain form:** `omega_photon_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `omega_photon_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z >= 0, finite, when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

### omega_neutrino

**In plain words:** Tells you what share of the total density is neutrinos at a redshift. Neutrinos are very light particles. Use it for the early universe.

**More detail:** This is the share of the critical density that [neutrinos](https://en.wikipedia.org/wiki/Neutrino) hold. The library treats them as massless, with a number of kinds that you gave as `n_eff`. It is 0 for a model with no radiation. Its density grows as `(1+z)^4` into the past, like the density of light.

**How it fits:** See [omega_photon](#omega_photon) for the light share, and [critical_density](#critical_density) to turn a share into kg/m^3.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit. It is 0 for a model with no radiation.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the neutrino density to this redshift and divides by the total.

**Sources:** Hogg (1999), see-also, locator: missing; not read. Method: docs/methods/density.md#omega_neutrino.

**Uncertain form:** `omega_neutrino_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `omega_neutrino_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z >= 0, finite, when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

### omega_curvature

**In plain words:** Tells you what share of the total density comes from the bend of space at a redshift. It is 0 for a flat universe.

**More detail:** The [curvature](https://en.wikipedia.org/wiki/Shape_of_the_universe) share is not a real kind of matter. It is a term in the Friedmann equation that stands for the bend of space. It is 0 for a model that you made with `Cosmology::flat`. It is above 0 for an open universe and below 0 for a closed universe. It fades toward 0 far in the past, because the density of matter and radiation grows faster with redshift than the curvature term, which grows as `(1+z)^2`.

**How it fits:** Space bends the distances: see [transverse_comoving_distance](#transverse_comoving_distance). Use [Cosmology::new](#cosmologynew) to make a model with a curvature.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit. It is above 0 for an open model and below 0 for a closed model.

**It fails when:** `z` is not finite or is below 0. Or the total density is not above 0 at this `z`.

**Method:** It scales the curvature term to this redshift and divides by the total.

**Sources:** Hogg (1999), see-also, locator: Eq. (7), Sect. 2, p. 2; read directly. Method: docs/methods/density.md#omega_curvature.

**Uncertain form:** `omega_curvature_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `omega_curvature_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z >= 0, finite, when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

### critical_density

**In plain words:** Tells you how much mass in each cubic metre makes the universe exactly flat, at a redshift. Use it to turn density fractions into real densities.

**More detail:** The [critical density](https://en.wikipedia.org/wiki/Friedmann_equations) is the density that makes space exactly flat. It is `3 H^2 / (8 pi G)`, with `H` the Hubble parameter at `z` and `G` the gravity constant. For `h0` = 70 it is about 9.2e-27 kg/m^3 today, which is about five or six hydrogen atoms in each cubic metre. Multiply it by a density parameter to get a real density.

**How it fits:** It builds on [hubble_parameter](#hubble_parameter). Use it with [omega_matter](#omega_matter) and the other share functions.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The critical density in kg/m^3.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It computes three times the square of the Hubble parameter, divided by eight pi times the gravity constant.

**Sources:** Hogg (1999), see-also, locator: Eq. (5), Sect. 2, p. 2 (`Omega_M` = 1 gives the critical density; the document gives it only as 7.5e21 h^-1 Msun `D_H^-3`); read directly.; Codata (2018), constants, locator: missing; not read. Method: docs/methods/density.md#critical_density. Not complete: The factor K uses G (CODATA 2018 value); the value was not read..

**Uncertain form:** `critical_density_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `critical_density_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z >= 0, finite, when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

### dark_energy_density_scale

**In plain words:** Tells you how much the dark energy density changed since today, at a redshift. Use it to compare dark energy models.

**More detail:** This is the density of dark energy at redshift `z` divided by its density today. For a cosmological constant it is always 1. For a constant `w` it is `(1+z)^(3(1+w))`. For the `w0` and `wa` form it is `(1+z)^(3(1+w0+wa)) exp(-3 wa z / (1+z))`. A value above 1 in the past means that the dark energy was denser then.

**How it fits:** See [dark_energy_w](#dark_energy_w) for the rule that gives this change, and [omega_dark_energy](#omega_dark_energy) for the share of the total.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A number with no unit. It is 1 at redshift 0, and always 1 for a cosmological constant.

**It fails when:** `z` is not finite or is below 0. Or the result does not fit in the number type.

**Method:** It uses the closed formula of the dark energy model of `c`.

**Sources:** Chevallier (2001), see-also, locator: missing; not read.; Linder (2003), see-also, locator: missing; not read. Method: docs/methods/density.md#dark_energy_density_scale.

**Uncertain form:** `dark_energy_density_scale_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `dark_energy_density_scale_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z >= 0, finite, when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

### dark_energy_w

**In plain words:** Tells you the pressure ratio of dark energy at a redshift. This ratio is called `w`. Use it to see how a dark energy model changes with time.

**More detail:** The [equation of state](https://en.wikipedia.org/wiki/Equation_of_state_(cosmology)) `w` is the pressure of dark energy divided by its energy density (with `c` squared). A cosmological constant has `w = -1`. In the `w0` and `wa` form (also named CPL), `w` changes with the scale factor `a` as `w0 + wa (1 - a)`, so `w0` is the value today. A value of `w` near -1 acts like a cosmological constant.

**How it fits:** It tells you the rule behind [dark_energy_density_scale](#dark_energy_density_scale). You choose the rule when you make the model with [Cosmology::flat](#cosmologyflat).

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The value of `w`, with no unit. It is -1 for a cosmological constant.

**It fails when:** `z` is not finite or is below 0.

**Method:** It evaluates the `w` rule of the dark energy model of `c`.

**Sources:** Chevallier (2001), see-also, locator: missing; not read.; Linder (2003), see-also, locator: missing; not read. Method: docs/methods/density.md#dark_energy_w.

**Uncertain form:** `dark_energy_w_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `dark_energy_w_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z >= 0, finite, when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

## Distances

In an expanding universe, "how far" has more than one answer. The three main answers differ by a factor of `1 + z`. Pick the one that matches what you measure: brightness, size or position.

![Three horizontal bars, drawn to scale, for one galaxy at redshift 1: the angular diameter distance is 1652 Mpc, the comoving distance 3304 Mpc and the luminosity distance 6608 Mpc.](../images/three-distances-at-z1.svg)

![A line chart of the comoving, luminosity and angular diameter distances against redshift from 0 to 4. The luminosity distance rises fastest. The angular diameter distance peaks near 1745 Mpc and then falls.](../images/distances-vs-redshift.svg)

### hubble_distance

**In plain words:** Tells you the basic length scale of the model: the speed of light divided by the Hubble constant. Use it as a quick scale for distances.

**More detail:** The Hubble distance is the speed of light divided by the Hubble constant. For `h0` = 70 it is about 4282.7 Mpc. It is a yardstick for the distances of the model. The other distance functions multiply it by a dimensionless integral.

**How it fits:** [comoving_distance](#comoving_distance) uses it as the scale. [hubble_time](#hubble_time) is the matching time.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.

**Result:** The Hubble distance in Mpc.

**It fails when:** It does not fail. The model is checked when you make it.

**Method:** It divides the speed of light by the Hubble constant.

**Sources:** Hogg (1999), see-also, locator: Eq. (4), Sect. 2, p. 1; read directly. Method: docs/methods/transverse.md#hubble_distance.

**Uncertain form:** `hubble_distance_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `hubble_distance_propagate` also takes a correlation matrix. Limits that give a near_limit warning: none (model values only), when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

### comoving_distance

**In plain words:** Tells you how far away an object is today, along the line of sight, when you know its redshift. Use it for maps of galaxies.

**More detail:** The [comoving distance](https://en.wikipedia.org/wiki/Comoving_and_proper_distances) is the length that you would measure along your line of sight to the object, if the expansion stopped today. It is the Hubble distance times the integral of `1 / E(z')` from redshift 0 to `z`. The code computes this integral with [Gauss-Legendre quadrature](https://en.wikipedia.org/wiki/Gauss%E2%80%93Legendre_quadrature): an 8-point rule that it applies to smaller and smaller pieces of the range until two estimates agree. The result is accurate to a few units of the rounding limit of the number type. For a flat model with `h0` = 70 and a matter share of 0.3 (no radiation), the distance at redshift 1 is about 3304 Mpc.

**How it fits:** It uses [inv_e_function](#inv_e_function). [transverse_comoving_distance](#transverse_comoving_distance) adds the bend of space, and the two functions give the same value in a flat model. [redshift_at_comoving_distance](#redshift_at_comoving_distance) goes the other way.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The comoving distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It integrates the inverse expansion ratio from redshift 0 to `z` with a fixed Gauss rule.

**Sources:** Hogg (1999), see-also, locator: Eq. (15), Sect. 4, p. 4; read directly. Method: docs/methods/distance.md#comoving_distance.

**Uncertain form:** `comoving_distance_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `comoving_distance_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z >= 0, finite; integral finite, when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

### transverse_comoving_distance

**In plain words:** Tells you the distance to use to convert an angle on the sky into a length across the line of sight, today. It differs from the line-of-sight distance only in a curved universe.

**More detail:** This is the comoving distance across the line of sight: the length in today's space that matches an angle in the sky. In a flat universe it equals [comoving_distance](#comoving_distance). In an open universe it is larger, with a hyperbolic sine in the formula. In a closed universe it is smaller, with a sine, and it has no value at or beyond the far side of the closed universe. The factor is smooth through the flat case, so a tiny curvature gives a tiny change.

**How it fits:** [luminosity_distance](#luminosity_distance) and [angular_diameter_distance](#angular_diameter_distance) build on it. [comoving_kpc_per_arcmin](#comoving_kpc_per_arcmin) and [comoving_volume](#comoving_volume) use it as well.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The transverse comoving distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It takes the comoving distance and bends it by the curvature of the model.

**Sources:** Hogg (1999), see-also, locator: Eq. (16), Sect. 5, p. 4; read directly. Method: docs/methods/transverse.md#transverse_comoving_distance.

**Uncertain form:** `transverse_comoving_distance_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `transverse_comoving_distance_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z >= 0, finite; closed model below the antipode, when the nominal value is within 2 std_dev of the limit. Corners: seam: curvature sign at ok0 = 0 (sinh, linear, sin); a corner (step at most 1 % of the std_dev) gives a warning, a jump makes that output unavailable with a reason. Jumps where an output is unavailable: only where the step is larger than 1 % of the std_dev.

### luminosity_distance

**In plain words:** Tells you the distance that links how bright an object looks to how bright it really is. Use it for supernovae and other standard candles.

**More detail:** The [luminosity distance](https://en.wikipedia.org/wiki/Luminosity_distance) is the distance that makes the inverse-square law work for a far object: the flux that you measure is the true power divided by `4 pi` times this distance squared. The library gives it as `(1 + z)` times the transverse comoving distance. The flux falls by `(1 + z)^2` more than the plain inverse-square law says: each photon lost energy to the stretch, and the photons arrive less often. At redshift 1, for a flat model with `h0` = 70 and a matter share of 0.3 (no radiation), it is about 6608 Mpc, which is twice the comoving distance of 3304 Mpc.

**How it fits:** It starts from [transverse_comoving_distance](#transverse_comoving_distance). [distance_modulus](#distance_modulus) gives the same distance in magnitudes, and [redshift_at_luminosity_distance](#redshift_at_luminosity_distance) goes back to the redshift.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The luminosity distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the transverse comoving distance by one plus `z`.

**Sources:** Hogg (1999), see-also, locator: Eq. (21), Sect. 7, p. 6; read directly. Method: docs/methods/distance.md#luminosity_distance.

**Uncertain form:** `luminosity_distance_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `luminosity_distance_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z >= 0, finite; integral finite, when the nominal value is within 2 std_dev of the limit. Corners: seam: curvature sign at ok0 = 0 (analytic corner, step 0); a corner (step at most 1 % of the std_dev) gives a warning, a jump makes that output unavailable with a reason. Jumps where an output is unavailable: only where the step is larger than 1 % of the std_dev.

### angular_diameter_distance

**In plain words:** Tells you the distance that links the size of an object to the angle it covers in the sky. Use it to find the real size of a galaxy or a cluster.

**More detail:** The [angular diameter distance](https://en.wikipedia.org/wiki/Angular_diameter_distance) is the distance that you divide a size by to get the angle in the sky, for small angles. The library gives it as the transverse comoving distance divided by `1 + z`. This distance does not always grow: in the model of the second drawing of the Distances section it rises to about 1745 Mpc between redshift 1.5 and 1.75 and then falls, so far galaxies look larger than a nearer galaxy of the same size would.

**How it fits:** Use [proper_kpc_per_arcmin](#proper_kpc_per_arcmin) to get kpc for each arcminute. Use [angular_diameter_distance_between](#angular_diameter_distance_between) when the observer is not at redshift 0.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The angular diameter distance in Mpc.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It divides the transverse comoving distance by one plus `z`.

**Sources:** Hogg (1999), see-also, locator: Eq. (18), Sect. 6, p. 5; read directly. Method: docs/methods/distance.md#angular_diameter_distance.

**Uncertain form:** `angular_diameter_distance_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `angular_diameter_distance_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z >= 0, finite; integral finite, when the nominal value is within 2 std_dev of the limit. Corners: seam: curvature sign at ok0 = 0 (analytic corner, step 0); a corner (step at most 1 % of the std_dev) gives a warning, a jump makes that output unavailable with a reason. Jumps where an output is unavailable: only where the step is larger than 1 % of the std_dev.

### comoving_distance_between

**In plain words:** Tells you how far apart two objects are along the line of sight, when you know both redshifts.

**More detail:** This is the comoving distance between two redshifts on the line of sight. The code finds one integral from `z1` to `z2`, and not the difference of two distances from today. So two near redshifts keep their relative accuracy. When the two redshifts are equal, the result is exactly 0.

**How it fits:** It is the first step of [angular_diameter_distance_between](#angular_diameter_distance_between). For a start at redshift 0, use [comoving_distance](#comoving_distance).

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z1` and `z2`: two redshifts, no unit. Both finite and at least 0. `z2` must be at least `z1`.

**Result:** The comoving distance between the two redshifts in Mpc.

**It fails when:** `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It integrates the inverse expansion ratio from `z1` to `z2`.

**Sources:** Hogg (1999), see-also, locator: missing; not read. Method: docs/methods/transverse.md#comoving_distance_between.

**Uncertain form:** `comoving_distance_between_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `comoving_distance_between_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z1, z2 >= 0, finite; either order, when the nominal value is within 2 std_dev of the limit. Corners: seam: curvature sign at ok0 = 0; a corner (step at most 1 % of the std_dev) gives a warning, a jump makes that output unavailable with a reason. Jumps where an output is unavailable: only where the step is larger than 1 % of the std_dev.

### angular_diameter_distance_between

**In plain words:** Tells you the distance that links size and angle for an object at `z2` seen from an observer at `z1`. Use it for gravitational lenses.

**More detail:** This is the angular diameter distance for an object at `z2` seen by an observer at `z1`. A [gravitational lens](https://en.wikipedia.org/wiki/Gravitational_lens) needs it: the distance from the lens to the source is not the difference of two angular diameter distances from us. The code takes the comoving distance between the redshifts, bends it with the curvature factor of that distance, and divides by `1 + z2`. A closed model gives no value at or beyond the far side of the universe.

**How it fits:** It builds on [comoving_distance_between](#comoving_distance_between). For an observer at redshift 0, use [angular_diameter_distance](#angular_diameter_distance).

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z1` and `z2`: two redshifts, no unit. Both finite and at least 0. `z2` must be at least `z1`.

**Result:** The angular diameter distance in Mpc.

**It fails when:** `z1` or `z2` is not finite or is below 0, or `z2` is below `z1`. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It bends the comoving distance between the two redshifts by the curvature and divides by one plus `z2`.

**Sources:** Hogg (1999), see-also, locator: Eq. (19), Sect. 6, p. 5; read directly. Method: docs/methods/transverse.md#angular_diameter_distance_between.

**Uncertain form:** `angular_diameter_distance_between_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `angular_diameter_distance_between_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z1, z2 >= 0, finite; either order, when the nominal value is within 2 std_dev of the limit. Corners: seam: curvature sign at ok0 = 0; a corner (step at most 1 % of the std_dev) gives a warning, a jump makes that output unavailable with a reason. Jumps where an output is unavailable: only where the step is larger than 1 % of the std_dev.

### distance_modulus

**In plain words:** Tells you the difference between how bright an object looks and how bright it really is, in magnitudes. Use it to compare supernova data with a model.

**More detail:** The [distance modulus](https://en.wikipedia.org/wiki/Distance_modulus) is the difference `m - M` between the apparent [magnitude](https://en.wikipedia.org/wiki/Magnitude_(astronomy)) and the absolute magnitude of an object. Magnitudes are a logarithmic scale of brightness, so the library computes it as `5 log10(D_L / Mpc) + 25`. For a flat model with `h0` = 70 and a matter share of 0.3 (no radiation), the modulus at redshift 1 is about 44.10 magnitudes. At redshift 0 the luminosity distance is 0, so the function gives an error.

**How it fits:** It is a rescaled [luminosity_distance](#luminosity_distance). [redshift_at_distance_modulus](#redshift_at_distance_modulus) gives the redshift back from a measured modulus.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The distance modulus in magnitudes.

**It fails when:** `z` is not finite or is below 0. Or the luminosity distance is 0, which happens at `z` = 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It takes five times the base-10 logarithm of the luminosity distance in Mpc and adds 25.

**Sources:** Hogg (1999), see-also, locator: Eq. (25), Sect. 7, p. 7; read directly. Method: docs/methods/scale.md#distance_modulus.

**Uncertain form:** `distance_modulus_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `distance_modulus_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z > 0 (distance must be positive), when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

### proper_kpc_per_arcmin

**In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object was when its light left. Use it to turn an angle on an image into a real size.

**More detail:** This is the real size, in kiloparsecs, of a patch of sky one [arcminute](https://en.wikipedia.org/wiki/Minute_and_second_of_arc) wide, as it was when the light left. The library multiplies the angular diameter distance by the angle of one arcminute in radians (about 2.9e-4). For a flat model with `h0` = 70 and a matter share of 0.3 (no radiation), one arcminute spans about 480.5 kpc at redshift 1.

**How it fits:** It starts from [angular_diameter_distance](#angular_diameter_distance). For the size that the patch has today, use [comoving_kpc_per_arcmin](#comoving_kpc_per_arcmin).

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A length in kpc for each arcminute, at the time of emission.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the angular diameter distance by the angle of one arcminute.

**Sources:** Hogg (1999), see-also, locator: Sect. 6, p. 5 (`D_A` converts an angular separation into a proper separation; Eq. (18)); read directly. Method: docs/methods/scale.md#proper_kpc_per_arcmin.

**Uncertain form:** `proper_kpc_per_arcmin_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `proper_kpc_per_arcmin_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z >= 0, finite, when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

### comoving_kpc_per_arcmin

**In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, measured as today. Use it for maps in comoving units.

**More detail:** This is the length in kiloparsecs, in today's (comoving) coordinates, that one arcminute spans at redshift `z`. It is the proper scale times `1 + z`. Use it on a map of galaxy positions: two galaxies on the map are this far apart today.

**How it fits:** It starts from [transverse_comoving_distance](#transverse_comoving_distance). The size at the time of emission is [proper_kpc_per_arcmin](#proper_kpc_per_arcmin).

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** A length in comoving kpc for each arcminute.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the transverse comoving distance by the angle of one arcminute.

**Sources:** Hogg (1999), see-also, locator: Sect. 5, p. 4 (the comoving separation is `D_M` delta-theta; Eq. (16)); read directly. Method: docs/methods/scale.md#comoving_kpc_per_arcmin.

**Uncertain form:** `comoving_kpc_per_arcmin_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `comoving_kpc_per_arcmin_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z >= 0, finite, when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

## Volumes

### comoving_volume

**In plain words:** Tells you how much space lies inside a shell around us, up to a redshift, over the whole sky. Use it to count how many galaxies a survey can hold.

**More detail:** The [comoving volume](https://en.wikipedia.org/wiki/Comoving_and_proper_distances) is the volume of space, in today's coordinates, inside the shell at redshift `z`, for the whole sky. In a flat universe it is the volume of a sphere, `4 pi / 3` times the comoving distance cubed. In a curved universe the code uses a form that stays accurate near zero curvature and that matches the flat volume when the curvature is 0. For a flat model with `h0` = 70 and a matter share of 0.3 (no radiation), the volume to redshift 1 is about 1.5e11 Mpc^3. A closed model gives no value at or beyond the far side of the universe.

**How it fits:** [differential_comoving_volume](#differential_comoving_volume) gives the volume of a thin shell. [comoving_distance](#comoving_distance) is the radius of the flat sphere.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The comoving volume in Mpc^3.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It uses the volume of a sphere in flat space and the curved-space form for an open or closed model.

**Sources:** Hogg (1999), see-also, locator: Eq. (29), Sect. 9, p. 8; read directly. Method: docs/methods/volume.md#comoving_volume.

### differential_comoving_volume

**In plain words:** Tells you how much space lies in a thin slice of redshift, in one patch of sky. Use it to predict how many objects a survey sees at each redshift.

**More detail:** This is the volume of a thin shell for each unit of redshift and each [steradian](https://en.wikipedia.org/wiki/Steradian) of sky. It is the Hubble distance times the square of the transverse comoving distance, divided by `E(z)`. Multiply it by the sky area of a survey, in steradians, and by the width of a redshift slice to get the volume that the survey sees in that slice.

**How it fits:** [comoving_volume](#comoving_volume) holds the total up to `z`. The pieces are [hubble_distance](#hubble_distance), [transverse_comoving_distance](#transverse_comoving_distance) and [inv_e_function](#inv_e_function).

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The volume in Mpc^3 for each unit of redshift and each steradian (a steradian is a unit of sky area).

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It multiplies the square of the transverse distance by the Hubble distance and the inverse expansion ratio.

**Sources:** Hogg (1999), see-also, locator: Eq. (28), Sect. 9, p. 7; read directly. Method: docs/methods/volume.md#differential_comoving_volume.

**Uncertain form:** `differential_comoving_volume_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `differential_comoving_volume_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z >= 0, finite, when the nominal value is within 2 std_dev of the limit. Corners: seam: curvature sign at ok0 = 0; a corner (step at most 1 % of the std_dev) gives a warning, a jump makes that output unavailable with a reason. Jumps where an output is unavailable: only where the step is larger than 1 % of the std_dev.

## Times

### hubble_time

**In plain words:** Tells you the basic time scale of the model: one divided by the Hubble constant. It is about the age of the universe.

**More detail:** The Hubble time `1 / H0` is a rough guess of the age of the universe, if the expansion rate had always been the same. For `h0` = 70 it is about 13.97 Gyr. The library gives it in gigayears, with a gigayear of 10^9 Julian years. It does not depend on the matter or dark energy, so the real [age of the universe](https://en.wikipedia.org/wiki/Age_of_the_universe) differs from it.

**How it fits:** [age](#age) gives the real age and [lookback_time](#lookback_time) the time since emission. [hubble_distance](#hubble_distance) is the same scale in length.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.

**Result:** The Hubble time in Gyr (one Gyr is one billion years).

**It fails when:** It does not fail. The model is checked when you make it.

**Method:** It divides a fixed constant by the Hubble constant.

**Sources:** Hogg (1999), see-also, locator: Eq. (3), Sect. 2, p. 1; read directly. Method: docs/methods/time.md#hubble_time.

**Uncertain form:** `hubble_time_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `hubble_time_propagate` also takes a correlation matrix. Limits that give a near_limit warning: none (model values only), when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

### lookback_time

**In plain words:** Tells you how long ago the light of an object left it, when you know its redshift. Use it to say how old the light is.

**More detail:** The [lookback time](https://en.wikipedia.org/wiki/Lookback_time) is the time that the light of an object has travelled to reach us. The code integrates the time step of the expansion from redshift 0 to `z`, with the same [quadrature](https://en.wikipedia.org/wiki/Numerical_integration) as the distances. For a flat model with `h0` = 70 and a matter share of 0.3 (no radiation), the lookback time at redshift 1 is about 7.7 Gyr.

**How it fits:** The age of the universe then is [age](#age) at the same `z`. [redshift_at_lookback_time](#redshift_at_lookback_time) goes back from a time to a redshift.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The lookback time in Gyr.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It integrates the time step of the expansion from redshift 0 to `z`.

**Sources:** Hogg (1999), see-also, locator: Eq. (30), Sect. 10, p. 8; read directly. Method: docs/methods/time.md#lookback_time.

**Uncertain form:** `lookback_time_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `lookback_time_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z >= 0, finite, when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

### age

**In plain words:** Tells you how old the universe was when the light of an object left it. Use it to date events in the history of the universe.

**More detail:** The [age of the universe](https://en.wikipedia.org/wiki/Age_of_the_universe) at redshift `z` is the time from the big bang to the moment when the light left. The code integrates the time step from the earliest time to `z`. For a flat model with `h0` = 70 and a matter share of 0.3 (no radiation), the age is about 13.47 Gyr today and about 5.75 Gyr at redshift 1. The two numbers add up: the age today is the age at `z` plus the lookback time of `z`. A model that has no big bang gives no value.

**How it fits:** Compare it with [lookback_time](#lookback_time), which counts from today. [redshift_at_age](#redshift_at_age) goes back from an age to a redshift.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `z`: the redshift, no unit. Finite and at least 0.

**Result:** The age in Gyr.

**It fails when:** `z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `z`, or the result does not fit in the number type.

**Method:** It integrates the time step of the expansion from redshift `z` to the earliest time.

**Sources:** Hogg (1999), see-also, locator: missing; not read. Method: docs/methods/time.md#age.

**Uncertain form:** `age_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `age_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z >= 0, finite; integral finite, when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

## Redshift from a measured value

### redshift_at_comoving_distance

**In plain words:** Tells you the redshift of an object, when you know its comoving distance. Use it to turn a map position into a redshift.

**More detail:** This function inverts [comoving_distance](#comoving_distance). The code has no formula for the redshift, so it searches. It brackets the answer (up to redshift 1e12), then narrows it with [bisection](https://en.wikipedia.org/wiki/Bisection_method) and the [Illinois method](https://en.wikipedia.org/wiki/Regula_falsi#The_Illinois_algorithm), and it stops at the rounding limit of the number type or fails after 200 steps. A closed model whose forward function does not rise with `z` is outside the contract. A distance of 0 gives redshift 0.

**How it fits:** It is the reverse of [comoving_distance](#comoving_distance). For a luminosity distance, use [redshift_at_luminosity_distance](#redshift_at_luminosity_distance).

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `value`: the comoving distance in Mpc. Finite and at least 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It searches for the redshift with a bracket and bisection on `comoving_distance`.

**Sources:** Hogg (1999), see-also, locator: missing; not read. Method: docs/methods/inverse.md#redshift_at_comoving_distance.

**Uncertain form:** `redshift_at_comoving_distance_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `redshift_at_comoving_distance_propagate` also takes a correlation matrix. Limits that give a near_limit warning: value > 0 and below the horizon of the model, when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

### redshift_at_luminosity_distance

**In plain words:** Tells you the redshift of an object, when you know its luminosity distance. Use it when you measure how bright a standard candle is.

**More detail:** This function inverts [luminosity_distance](#luminosity_distance). The code has no formula for the redshift, so it searches. It brackets the answer (up to redshift 1e12), then narrows it with [bisection](https://en.wikipedia.org/wiki/Bisection_method) and the [Illinois method](https://en.wikipedia.org/wiki/Regula_falsi#The_Illinois_algorithm), and it stops at the rounding limit of the number type or fails after 200 steps. A closed model whose forward function does not rise with `z` is outside the contract. A round trip works: for the flat model with `h0` = 70 and a matter share of 0.3 (no radiation), the luminosity distance of redshift 1 gives back a redshift of 1.

**How it fits:** It is the reverse of [luminosity_distance](#luminosity_distance). [redshift_at_distance_modulus](#redshift_at_distance_modulus) does the same from magnitudes.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `value`: the luminosity distance in Mpc. Finite and at least 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It searches for the redshift with a bracket and bisection on `luminosity_distance`.

**Sources:** Hogg (1999), see-also, locator: missing; not read. Method: docs/methods/inverse.md#redshift_at_luminosity_distance.

**Uncertain form:** `redshift_at_luminosity_distance_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `redshift_at_luminosity_distance_propagate` also takes a correlation matrix. Limits that give a near_limit warning: value > 0 and below the horizon of the model, when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

### redshift_at_distance_modulus

**In plain words:** Tells you the redshift of an object, when you know its distance modulus. Use it for supernova magnitudes.

**More detail:** This function turns the modulus into a luminosity distance with `d = 10^((value - 25) / 5)` Mpc. Then it solves for the redshift as [redshift_at_luminosity_distance](#redshift_at_luminosity_distance) does. The search first brackets the answer, then narrows it with [bisection](https://en.wikipedia.org/wiki/Bisection_method) and the [Illinois method](https://en.wikipedia.org/wiki/Regula_falsi#The_Illinois_algorithm), for at most 200 steps. A modulus that gives a distance too large for the number type gives an error.

**How it fits:** It is the reverse of [distance_modulus](#distance_modulus). Use [redshift_at_luminosity_distance](#redshift_at_luminosity_distance) when you have Mpc and not magnitudes.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `value`: the distance modulus in magnitudes. Finite.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite, or the distance it gives is not a finite number, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It turns the modulus into a luminosity distance and searches for the redshift.

**Sources:** Hogg (1999), see-also, locator: missing; not read. Method: docs/methods/inverse.md#redshift_at_distance_modulus.

**Uncertain form:** `redshift_at_distance_modulus_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `redshift_at_distance_modulus_propagate` also takes a correlation matrix. Limits that give a near_limit warning: finite value in the range of the model, when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

### redshift_at_lookback_time

**In plain words:** Tells you the redshift of an object, when you know how long ago its light left. Use it to turn a time into a redshift.

**More detail:** This function inverts [lookback_time](#lookback_time). The code has no formula for the redshift, so it searches. It brackets the answer (up to redshift 1e12), then narrows it with [bisection](https://en.wikipedia.org/wiki/Bisection_method) and the [Illinois method](https://en.wikipedia.org/wiki/Regula_falsi#The_Illinois_algorithm), and it stops at the rounding limit of the number type or fails after 200 steps. A closed model whose forward function does not rise with `z` is outside the contract. A lookback time at or above the age of the universe today has no redshift, and the function gives an error.

**How it fits:** It is the reverse of [lookback_time](#lookback_time). For an age, use [redshift_at_age](#redshift_at_age).

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `value`: the lookback time in Gyr. Finite and at least 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It searches for the redshift with a bracket and bisection on `lookback_time`.

**Sources:**  Method: docs/methods/inverse_time.md#redshift_at_lookback_time.

**Uncertain form:** `redshift_at_lookback_time_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `redshift_at_lookback_time_propagate` also takes a correlation matrix. Limits that give a near_limit warning: value > 0 and below the age of the model, when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

### redshift_at_age

**In plain words:** Tells you the redshift at which the universe had a given age. Use it to ask what redshift matches a time after the start.

**More detail:** This function inverts [age](#age). The age falls as the redshift grows, so the code searches for the negative of the age, which rises. The code has no formula for the redshift, so it searches. It brackets the answer (up to redshift 1e12), then narrows it with [bisection](https://en.wikipedia.org/wiki/Bisection_method) and the [Illinois method](https://en.wikipedia.org/wiki/Regula_falsi#The_Illinois_algorithm), and it stops at the rounding limit of the number type or fails after 200 steps. A closed model whose forward function does not rise with `z` is outside the contract. An age above the age today has no redshift, and the function gives an error.

**How it fits:** It is the reverse of [age](#age). For a time since emission, use [redshift_at_lookback_time](#redshift_at_lookback_time).

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `value`: the age in Gyr. Finite and above 0.

**Result:** The redshift, no unit.

**It fails when:** `value` is not finite or is not above 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Method:** It searches for the redshift with a bracket and bisection on `age`.

**Sources:**  Method: docs/methods/inverse_time.md#redshift_at_age.

**Uncertain form:** `redshift_at_age_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `redshift_at_age_propagate` also takes a correlation matrix. Limits that give a near_limit warning: 0 < value <= age today, when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

### transfer_eh98

**In plain words:** Tells you how early pressure and gravity changed the strength of matter clumping across scales, including baryon oscillations.

**More detail:** Matter clumps under gravity, but in the early universe light pushed on the ordinary matter and made sound waves. The <abbr title="the factor by which the early universe changed the clumping of matter at each size scale">transfer function</abbr> shows how this changed the clumping at each wave number `k`. This function uses the fit of Eisenstein and Hu (1998) that keeps the wiggles of the [baryon acoustic oscillations](https://en.wikipedia.org/wiki/Baryon_acoustic_oscillations). It uses the sound horizon and the damping of small scales by light (Silk damping). The result goes to 1 at small `k`, which are the large scales.

**How it fits:** It is the shape factor inside [power_spectrum_eh98](#power_spectrum_eh98). [transfer_eh98_nowiggle](#transfer_eh98_nowiggle) gives the smooth form.

**Inputs:** `k` in h/Mpc, finite and at least 0; density fractions `omega_m > 0`
and `0 < omega_b <= omega_m`; `h > 0`, dimensionless; `t_cmb > 0` in K.
All inputs must be finite. Call through `ricemath_cosmo::transfer_eh98`.

**Result:** A dimensionless transfer function, tending to 1 at small `k`.

**It fails when:** an input is outside its range or the result is not finite.

**Method:** The baryonic and cold dark matter fits of Eisenstein and Hu (1998),

**Sources:** Eisenstein (1998), formula, locator: Section 2, Eqs. (2)-(7), (10)-(12), (14)-(24), and Section 3.3; read directly. Method: docs/methods/transfer_eh98.md#transfer_eh98.
including the sound horizon and Silk damping.

```rust
use ricemath_cosmo::transfer_eh98::transfer_eh98;
let t = transfer_eh98(0.1_f64, 0.3, 0.05, 0.7, 2.725).unwrap();
assert!(t > 0.0 && t < 1.0);
```

**Uncertain form:** `transfer_eh98_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `transfer_eh98_propagate` also takes a correlation matrix. Limits that give a near_limit warning: k > 0; 0 < omega_b <= omega_m; h, t_cmb > 0, when the nominal value is within 2 std_dev of the limit. Corners: seam: sinc at x = 1e-8 (series to sin x / x); a corner (step at most 1 % of the std_dev) gives a warning, a jump makes that output unavailable with a reason. Jumps where an output is unavailable: only where the step is larger than 1 % of the std_dev.

### transfer_eh98_nowiggle

**In plain words:** Tells you the smooth change in matter clumping across scales, with the baryon oscillations removed.

**More detail:** This is the same transfer function with the baryon wiggles removed. It uses the smooth fit of Eisenstein and Hu (1998), with an effective shape parameter. It also accepts zero baryons. Use it as a smooth reference line, so that you can see the wiggles of [transfer_eh98](#transfer_eh98) as a ratio.

**How it fits:** Compare it with [transfer_eh98](#transfer_eh98), which keeps the wiggles.

**Inputs:** The same as `transfer_eh98`, with zero baryon density also allowed.
Call through `ricemath_cosmo::transfer_eh98`.

**Result:** A dimensionless smooth transfer function, tending to 1 at small `k`.

**It fails when:** an input is outside its range or the result is not finite.

**Method:** The effective shape parameter and smooth fit of Eisenstein and Hu (1998).

**Sources:** Eisenstein (1998), formula, locator: Section 2, Eqs. (26), (28)-(31), and Section 3.3; read directly. Method: docs/methods/transfer_eh98.md#transfer_eh98_nowiggle.

```rust
use ricemath_cosmo::transfer_eh98::transfer_eh98_nowiggle;
let t = transfer_eh98_nowiggle(0.1_f64, 0.3, 0.05, 0.7, 2.725).unwrap();
assert!(t > 0.0 && t < 1.0);
```

**Uncertain form:** `transfer_eh98_nowiggle_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `transfer_eh98_nowiggle_propagate` also takes a correlation matrix. Limits that give a near_limit warning: k >= 0; 0 < omega_b <= omega_m; h, t_cmb > 0, when the nominal value is within 2 std_dev of the limit. Corners: seam: sinc at x = 1e-8 is not used; a corner (step at most 1 % of the std_dev) gives a warning, a jump makes that output unavailable with a reason. Jumps where an output is unavailable: only where the step is larger than 1 % of the std_dev.

### power_spectrum_eh98

**In plain words:** Tells you how strongly matter clumps at a given size scale and redshift. Use it to compare a model with galaxy surveys.

**More detail:** The [matter power spectrum](https://en.wikipedia.org/wiki/Matter_power_spectrum) says how much matter clumps at each scale. This function builds it as `P(k, z) = A k^n_s T(k)^2 D(z)^2`. Here `A` is the amplitude, `n_s` is the spectral index, which sets the slope of the first clumps, `T` is [transfer_eh98](#transfer_eh98) and `D` is the growth of clumping with time, which is 1 today. It works for linear clumping only, so it does not describe the strongest clumps.

**How it fits:** To set the amplitude from a measured value of sigma8, use [amplitude_from_sigma8](#amplitude_from_sigma8). To check an amplitude, use [sigma8_from_amplitude](#sigma8_from_amplitude).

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

**Sources:** Eisenstein (1998), formula, locator: Section 2, text after Eq. (1); read directly.; Heath (1977), see-also, locator: missing; not read. Method: docs/methods/power_spectrum.md#power_spectrum_eh98.

**Uncertain form:** `power_spectrum_eh98_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `power_spectrum_eh98_propagate` also takes a correlation matrix. Limits that give a near_limit warning: k >= 0, z >= 0, finite n_s, amplitude >= 0, when the nominal value is within 2 std_dev of the limit. Corners: seam: k = 0 regime; integration pieces; a corner (step at most 1 % of the std_dev) gives a warning, a jump makes that output unavailable with a reason. Jumps where an output is unavailable: only where the step is larger than 1 % of the std_dev.

### sigma8_from_amplitude

**In plain words:** Tells you how lumpy matter is inside spheres of 8 Mpc/h, for a given amplitude. Use it to check the amplitude against the usual sigma8 number.

**More detail:** <abbr title="the root-mean-square size of the clumping of matter inside spheres of radius 8 Mpc/h today">sigma8</abbr> is the root-mean-square size of the clumping inside spheres of radius 8 Mpc/h today. The code integrates the power spectrum, times the square of the top-hat window of a sphere, over the wave number from 1e-5 to 30 h/Mpc. The tests are made near a spectral index of 1. The parts of the integral outside these limits are not bounded for every spectral index.

**How it fits:** It integrates [power_spectrum_eh98](#power_spectrum_eh98). [amplitude_from_sigma8](#amplitude_from_sigma8) is its inverse.

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `n_s`: the spectral index, no unit. Finite.
- `amplitude`: the amplitude in (Mpc/h)^(3 + n_s). At least 0.
- `omega_b`: the baryon density fraction, no unit. Above 0 and at most `om0`.
- `t_cmb`: the temperature of the background light in kelvin. Above 0.

**Result:** sigma8, no unit.

**It fails when:** an input is outside its range, or the integral does not converge or is not finite.

**Method:** It integrates the power spectrum with a top-hat window of radius 8 Mpc/h

**Sources:** Eisenstein (1998), see-also, locator: Section 2, text after Eq. (1); read directly. Method: docs/methods/power_spectrum.md#sigma8_from_amplitude.
over k in [1e-5, 30] h/Mpc. Omitted tails are not bounded for arbitrary spectral indices.

**Uncertain form:** `sigma8_from_amplitude_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `sigma8_from_amplitude_propagate` also takes a correlation matrix. Limits that give a near_limit warning: amplitude >= 0, finite n_s, when the nominal value is within 2 std_dev of the limit. Corners: seam: integration pieces at x = 0.5; a corner (step at most 1 % of the std_dev) gives a warning, a jump makes that output unavailable with a reason. Jumps where an output is unavailable: only where the step is larger than 1 % of the std_dev.

### amplitude_from_sigma8

**In plain words:** Tells you which amplitude gives a chosen sigma8. Use it to fix the size of the power spectrum from a measured sigma8.

**More detail:** Astronomers often quote `sigma8` and not the amplitude `A`. The clumping scales with `A`, so `sigma8` squared scales with `A` as well. The code computes the integral once for amplitude 1, and then scales it to your sigma8. It gives an error when the integral is not above 0.

**How it fits:** It is the inverse of [sigma8_from_amplitude](#sigma8_from_amplitude). Give the result to [power_spectrum_eh98](#power_spectrum_eh98).

**Inputs:**
- `c`: the universe model, made with `Cosmology::flat` or `Cosmology::new`.
- `n_s`: the spectral index, no unit. Finite.
- `sigma8`: the target sigma8, no unit. Above 0.
- `omega_b`: the baryon density fraction, no unit. Above 0 and at most `om0`.
- `t_cmb`: the temperature of the background light in kelvin. Above 0.

**Result:** The amplitude in (Mpc/h)^(3 + n_s).

**It fails when:** an input is outside its range, or the integral does not converge or is not positive.

**Method:** It computes the variance for amplitude 1 and scales it to the target sigma8.

**Sources:**  Method: docs/methods/power_spectrum.md#amplitude_from_sigma8.

**Uncertain form:** `amplitude_from_sigma8_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `amplitude_from_sigma8_propagate` also takes a correlation matrix. Limits that give a near_limit warning: sigma8 > 0, finite n_s, when the nominal value is within 2 std_dev of the limit. Corners: seam: integration pieces at x = 0.5; a corner (step at most 1 % of the std_dev) gives a warning, a jump makes that output unavailable with a reason. Jumps where an output is unavailable: only where the step is larger than 1 % of the std_dev.

## Make a model

Every function above needs a model of the universe. Make it with these functions.

### Cosmology::flat

**In plain words:** Makes a model of a flat universe. Use it first, before any other function. You give the expansion rate and the matter share, and it works out the dark energy share.

**More detail:** A flat model has no curvature, so the dark energy share is fixed by the other shares: `ode0 = 1 - om0 - radiation`. The [dark energy](https://en.wikipedia.org/wiki/Dark_energy) can be a cosmological constant (`Lambda`), a constant `w`, or the `w0` and `wa` form. The code checks every input and returns an error with the name of the bad input.

**How it fits:** Make the radiation with [Radiation::new](#radiationnew) first. Use [Cosmology::new](#cosmologynew) when the universe is open or closed. Then pass the model to a distance, time or density function, for example [comoving_distance](#comoving_distance).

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

**More detail:** This constructor takes both `om0` and `ode0`. The curvature share is what remains: `ok0 = 1 - om0 - ode0 - radiation`. A value above 0 gives an open universe and a value below 0 gives a closed universe. The result is flat only when the shares add up to 1, and a rounding error can leave a tiny curvature. Use `Cosmology::flat` when you want exactly flat.

**How it fits:** It takes the same radiation as [Cosmology::flat](#cosmologyflat). Its models change [transverse_comoving_distance](#transverse_comoving_distance) and the distances built on it.

**Inputs:**
- `h0`: the Hubble constant in km/s/Mpc. Finite and above 0.
- `om0` and `ode0`: the matter and dark energy shares today, no unit. Finite and at least 0.
- `dark_energy` and `radiation`: as in `Cosmology::flat`.

**Result:** A checked `Cosmology`. Its curvature share is one minus all other shares.

**It fails when:** An input is outside its range, or the radiation density does not fit in the number type.

**Method:** It checks each input and derives the curvature share.

### Radiation::new

**In plain words:** Packs the light and neutrino settings of a model. Use it as the last input of `Cosmology::flat` or `Cosmology::new`.

**More detail:** Radiation here means the photons of the [cosmic microwave background](https://en.wikipedia.org/wiki/Cosmic_microwave_background) and the massless [neutrinos](https://en.wikipedia.org/wiki/Neutrino). The temperature `t_cmb0` gives the photon density by the law of [black-body radiation](https://en.wikipedia.org/wiki/Black-body_radiation). The number `n_eff` sets the neutrino density: it is `n_eff` times a fixed ratio to the photon density. Pass the temperature of today and not a temperature at some redshift. Use `Radiation::NONE` to leave radiation out.

**How it fits:** Pass the result to [Cosmology::flat](#cosmologyflat) or [Cosmology::new](#cosmologynew). The model then gives the shares [omega_photon](#omega_photon) and [omega_neutrino](#omega_neutrino).

**Inputs:**
- `t_cmb0`: the temperature of the cosmic microwave background today, in K. Use 2.725 for our universe.
- `n_eff`: the number of neutrino kinds, no unit. Use 3.046 for our universe.

**Result:** A `Radiation` value.

**It fails when:** It does not fail. `Cosmology::flat` and `Cosmology::new` check the values.

**Method:** It stores the two numbers.


## Recombination and baryon drag (Rust)

### recombination_redshift_hs96

**In plain words:** Estimates when the oldest freely travelling light was last scattered.

**More detail:** Early in the universe, the matter was a hot plasma that scattered light. Then the universe cooled, the matter became atoms, and light began to travel freely. This is [recombination](https://en.wikipedia.org/wiki/Recombination_(cosmology)). The function uses the fit of Hu and Sugiyama (equation E-1 of their paper) for the redshift of last scattering. The input is the two physical densities `Omega_b h^2` and `Omega_m h^2`. In the doc example the result is between 1000 and 1200.

**How it fits:** [drag_redshift_eh98](#drag_redshift_eh98) gives the redshift when matter stops being dragged by light. The two redshifts are close but not the same.

**Inputs:** Unitless physical densities `baryon_h2 = Omega_b h^2` and
`matter_h2 = Omega_m h^2`, where `h = H0 / (100 km/s/Mpc)`. The inclusive ranges
are [0.0025, 0.25] for baryons and [0.025, 0.64] for total matter. Baryons must
not exceed total matter. Bounds are rounded to the caller's float type.

**Result:** A unitless last-scattering redshift.

**It fails when:** Either input is nonfinite or outside its range, or baryons
exceed total matter. The function returns `Error::InvalidInput`.

**Method:** Evaluates Hu and Sugiyama equation (E–1) under the fixed recombination

**Sources:** Hu (1996), formula, locator: Appendix E, Eq. (E-1); read directly. Method: docs/methods/recombination.md#recombination_redshift_hs96.
assumptions listed below.

```rust
use ricemath_cosmo::recombination::recombination_redshift_hs96;
let z = recombination_redshift_hs96(0.0224_f64, 0.143)?;
assert!(z > 1000.0 && z < 1200.0);

**Uncertain form:** `recombination_redshift_hs96_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `recombination_redshift_hs96_propagate` also takes a correlation matrix. Limits that give a near_limit warning: 0.0025 <= baryon_h2 <= 0.25; 0.025 <= matter_h2; baryon_h2 <= matter_h2, when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

# Ok::<(), ricemath_cosmo::Error>(())
```

### drag_redshift_eh98

**In plain words:** Estimates when matter stops being dragged along by light.

**More detail:** Before recombination, light dragged the ordinary matter along. The baryon drag redshift is when this drag stopped. It matters for the [baryon acoustic oscillations](https://en.wikipedia.org/wiki/Baryon_acoustic_oscillations). The function uses equation 4 of Eisenstein and Hu (1998). Its allowed range for the total matter density is smaller than the range of the other fit, so that both fits sit inside the range of the transfer function. In the doc example the result is between 900 and 1100.

**How it fits:** Compare it with [recombination_redshift_hs96](#recombination_redshift_hs96). Both functions take the same two densities. [transfer_eh98](#transfer_eh98) uses the same Eisenstein and Hu work.

**Inputs:** The same unitless physical densities. The inclusive baryon range is
[0.0025, 0.25], the total matter range is [0.025, 0.25], and baryons must not
exceed total matter. Bounds are rounded to the caller's float type.

**Result:** A unitless baryon-drag redshift.

**It fails when:** Either input is nonfinite or outside its range, or baryons
exceed total matter. The function returns `Error::InvalidInput`.

**Method:** Evaluates Eisenstein and Hu equation (4), including their 1291

**Sources:** Eisenstein (1998), formula, locator: Eq. (4) and Section 3.3; read directly.; Hu (1996), range, locator: Appendix E; read directly. Method: docs/methods/recombination.md#drag_redshift_eh98.
normalization. The conservative API range intersects the HS96 range with EH98's
transfer-function matter range; it is not a separate drag accuracy claim from
that paper.

```rust
use ricemath_cosmo::recombination::drag_redshift_eh98;
let z = drag_redshift_eh98(0.0224_f32, 0.143)?;
assert!(z > 900.0 && z < 1100.0);

**Uncertain form:** `drag_redshift_eh98_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `drag_redshift_eh98_propagate` also takes a correlation matrix. Limits that give a near_limit warning: 0.0025 <= baryon_h2 <= 0.25; 0.025 <= matter_h2; baryon_h2 <= matter_h2, when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

# Ok::<(), ricemath_cosmo::Error>(())
```

Both fits use the standard recombination assumptions of the sources, including
HS96's fixed CMB temperature 2.726 K, neutrino radiation fraction 0.405 and helium
mass fraction about 0.23. They have no integration options. Numeric agreement
with the fit is distinct from physical accuracy. These functions are currently
available in Rust; other language bindings are separate tasks.


## Values with uncertainty

For a worked example, see the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/guide/numbers-with-an-uncertainty.md).

The plain calls above keep their signatures and results. Use a `MeasuredCosmology`
for uncertain model inputs, and one `Measured` redshift in the same argument position.
`Measured::new(value, std_dev)` checks the standard deviation; `Measured::exact(value)`
sets it to zero. The result displays any warning alongside its value and uncertainty. The type is shared by the ricemath libraries (`ricemath_core::measured`), so a measured value goes into another ricemath library with no conversion; `Measured::from_fraction` makes an input with no uncertainty from an exact fraction.
The units of each standard deviation are the units of that input or output.
The uncertainty is a first-order linear estimate; large uncertainties can need sampling.

The `_propagate` arrays use `[h0, om0, ode0, t_cmb0, n_eff, w0, wa, z]`.
The model argument selects flat/curved and the dark energy variant; array values supply
all numeric parameters. Flat models derive dark energy; Lambda ignores w0/wa and
constant-w ignores wa. Ignored coordinates have zero derivatives. Optional correlations
must be finite, symmetric, positive semidefinite, with diagonal 1. A singular matrix is allowed.
`f32` uncertainty calculations use `f64` and round once, while the nominal result keeps
exactly the plain call's bits. All exact inputs return zero standard deviation.

These 14 formulas have no jumps. Luminosity and angular diameter distances cross an
analytic corner at zero curvature: both side gradients agree and the step is zero.
Their warnings name `ok0` when the two-standard-deviation curvature interval crosses it.
An unavailable result reports a reason; it never contains a NaN or infinite uncertainty.
Growth accepts Lambda without radiation; uncertain CMB temperature at zero is unavailable
because nearby models do not satisfy that restriction. The plain-domain errors remain errors.

## Uncertain form of functions without their own section

**growth_factor:** `growth_factor_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `growth_factor_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z >= 0, finite; Lambda model, no radiation, when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

**growth_rate:** `growth_rate_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `growth_rate_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z >= 0, finite; Lambda model, no radiation, when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

**particle_horizon:** `particle_horizon_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `particle_horizon_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z >= 0, finite; integral finite, when the nominal value is within 2 std_dev of the limit. Corners: no corner or jump is known, so no seam warning. Jumps where an output is unavailable: none.

**sound_horizon:** `sound_horizon_u` takes the measured model and measured inputs in the plain order and returns the value with its std_dev; `sound_horizon_propagate` also takes a correlation matrix. Limits that give a near_limit warning: z >= 0, finite; 0 < ob0 <= om0, when the nominal value is within 2 std_dev of the limit. Corners: seam: ogamma0 = 0 regime; ob0 = om0 edge; a corner (step at most 1 % of the std_dev) gives a warning, a jump makes that output unavailable with a reason. Jumps where an output is unavailable: only where the step is larger than 1 % of the std_dev.

### omega_matter_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `omega_matter`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

**Sources:** same method as `omega_matter`.

**Sources:** same method as `omega_matter`.

### omega_matter_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `omega_matter`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

### omega_dark_energy_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `omega_dark_energy`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

**Sources:** same method as `omega_dark_energy`.

**Sources:** same method as `omega_dark_energy`.

### omega_dark_energy_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `omega_dark_energy`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

### omega_photon_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `omega_photon`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

**Sources:** same method as `omega_photon`.

**Sources:** same method as `omega_photon`.

### omega_photon_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `omega_photon`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

### omega_neutrino_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `omega_neutrino`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

**Sources:** same method as `omega_neutrino`.

**Sources:** same method as `omega_neutrino`.

### omega_neutrino_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `omega_neutrino`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

### omega_curvature_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `omega_curvature`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

**Sources:** same method as `omega_curvature`.

**Sources:** same method as `omega_curvature`.

### omega_curvature_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `omega_curvature`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

### critical_density_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `critical_density`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

**Sources:** same method as `critical_density`.

**Sources:** same method as `critical_density`.

### critical_density_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `critical_density`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

### dark_energy_density_scale_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `dark_energy_density_scale`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

**Sources:** same method as `dark_energy_density_scale`.

**Sources:** same method as `dark_energy_density_scale`.

### dark_energy_density_scale_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `dark_energy_density_scale`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

### dark_energy_w_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `dark_energy_w`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

**Sources:** same method as `dark_energy_w`.

**Sources:** same method as `dark_energy_w`.

### dark_energy_w_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `dark_energy_w`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

### growth_factor_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `growth_factor`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

**Sources:** same method as `growth_factor`.

**Sources:** same method as `growth_factor`.

### growth_factor_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `growth_factor`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

### growth_rate_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `growth_rate`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

**Sources:** same method as `growth_rate`.

**Sources:** same method as `growth_rate`.

### growth_rate_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `growth_rate`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

### comoving_distance_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `comoving_distance`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

**Sources:** same method as `comoving_distance`.

**Sources:** same method as `comoving_distance`.

### comoving_distance_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `comoving_distance`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

### luminosity_distance_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `luminosity_distance`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

**Sources:** same method as `luminosity_distance`.

**Sources:** same method as `luminosity_distance`.

### luminosity_distance_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `luminosity_distance`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

### angular_diameter_distance_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `angular_diameter_distance`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

**Sources:** same method as `angular_diameter_distance`.

**Sources:** same method as `angular_diameter_distance`.

### angular_diameter_distance_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `angular_diameter_distance`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

### e_function_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `e_function`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

**Sources:** same method as `e_function`.

**Sources:** same method as `e_function`.

### e_function_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `e_function`; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns; distances also warn at zero curvature. No jump occurs in this function.

### inv_e_function_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `inv_e_function`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

**Sources:** same method as `inv_e_function`.

**Sources:** same method as `inv_e_function`.

### inv_e_function_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `inv_e_function`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

### hubble_parameter_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `hubble_parameter`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

**Sources:** same method as `hubble_parameter`.

**Sources:** same method as `hubble_parameter`.

### hubble_parameter_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `hubble_parameter`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

### redshift_at_comoving_distance_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `redshift_at_comoving_distance`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A solved redshift uses the implicit derivative of the equation that is solved. The target `value` warns within two standard deviations of its range edge. Distances also warn near zero curvature. No jump occurs in this function.

**Sources:** same method as `redshift_at_comoving_distance`.

**Sources:** same method as `redshift_at_comoving_distance`.

### redshift_at_comoving_distance_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `redshift_at_comoving_distance`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A solved redshift uses the implicit derivative of the equation that is solved. The target `value` warns within two standard deviations of its range edge. Distances also warn near zero curvature. No jump occurs in this function.

### redshift_at_luminosity_distance_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `redshift_at_luminosity_distance`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A solved redshift uses the implicit derivative of the equation that is solved. The target `value` warns within two standard deviations of its range edge. Distances also warn near zero curvature. No jump occurs in this function.

**Sources:** same method as `redshift_at_luminosity_distance`.

**Sources:** same method as `redshift_at_luminosity_distance`.

### redshift_at_luminosity_distance_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `redshift_at_luminosity_distance`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A solved redshift uses the implicit derivative of the equation that is solved. The target `value` warns within two standard deviations of its range edge. Distances also warn near zero curvature. No jump occurs in this function.

### redshift_at_distance_modulus_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `redshift_at_distance_modulus`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A solved redshift uses the implicit derivative of the equation that is solved. The target `value` warns within two standard deviations of its range edge. Distances also warn near zero curvature. No jump occurs in this function.

**Sources:** same method as `redshift_at_distance_modulus`.

**Sources:** same method as `redshift_at_distance_modulus`.

### redshift_at_distance_modulus_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `redshift_at_distance_modulus`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A solved redshift uses the implicit derivative of the equation that is solved. The target `value` warns within two standard deviations of its range edge. Distances also warn near zero curvature. No jump occurs in this function.

### distance_modulus_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `distance_modulus`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

**Sources:** same method as `distance_modulus`.

**Sources:** same method as `distance_modulus`.

### distance_modulus_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `distance_modulus`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

### proper_kpc_per_arcmin_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `proper_kpc_per_arcmin`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

**Sources:** same method as `proper_kpc_per_arcmin`.

**Sources:** same method as `proper_kpc_per_arcmin`.

### proper_kpc_per_arcmin_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `proper_kpc_per_arcmin`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

### comoving_kpc_per_arcmin_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `comoving_kpc_per_arcmin`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

**Sources:** same method as `comoving_kpc_per_arcmin`.

**Sources:** same method as `comoving_kpc_per_arcmin`.

### comoving_kpc_per_arcmin_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `comoving_kpc_per_arcmin`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

### lookback_time_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `lookback_time`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

**Sources:** same method as `lookback_time`.

**Sources:** same method as `lookback_time`.

### lookback_time_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `lookback_time`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

### age_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `age`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

**Sources:** same method as `age`.

**Sources:** same method as `age`.

### age_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `age`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Distances also warn near zero curvature. No jump occurs in this function.

### redshift_at_lookback_time_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `redshift_at_lookback_time`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A solved redshift uses the implicit derivative of the equation that is solved. The target `value` warns within two standard deviations of its range edge. Distances also warn near zero curvature. No jump occurs in this function.

**Sources:** same method as `redshift_at_lookback_time`.

**Sources:** same method as `redshift_at_lookback_time`.

### redshift_at_lookback_time_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `redshift_at_lookback_time`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A solved redshift uses the implicit derivative of the equation that is solved. The target `value` warns within two standard deviations of its range edge. Distances also warn near zero curvature. No jump occurs in this function.

### redshift_at_age_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `redshift_at_age`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A solved redshift uses the implicit derivative of the equation that is solved. The target `value` warns within two standard deviations of its range edge. Distances also warn near zero curvature. No jump occurs in this function.

**Sources:** same method as `redshift_at_age`.

### redshift_at_age_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `redshift_at_age`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A solved redshift uses the implicit derivative of the equation that is solved. The target `value` warns within two standard deviations of its range edge. Distances also warn near zero curvature. No jump occurs in this function.

**Sources:** same method as `redshift_at_age`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### transverse_comoving_distance_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `transverse_comoving_distance`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Curvature within two standard deviations of 0 warns. No jump occurs in this function.

**Sources:** same method as `transverse_comoving_distance`.

**Sources:** same method as `transverse_comoving_distance`.

### transverse_comoving_distance_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `transverse_comoving_distance`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Curvature within two standard deviations of 0 warns. No jump occurs in this function.

### particle_horizon_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `particle_horizon`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. No jump occurs in this function.

**Sources:** same method as `particle_horizon`.

**Sources:** same method as `particle_horizon`.

### particle_horizon_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `particle_horizon`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. No jump occurs in this function.

### comoving_distance_between_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `comoving_distance_between`, in its order; `_propagate` takes the nine-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Curvature within two standard deviations of 0 warns. The order of the two redshifts does not matter. No jump occurs in this function.

### comoving_distance_between_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `comoving_distance_between`, in its order; `_propagate` takes the nine-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Curvature within two standard deviations of 0 warns. The order of the two redshifts does not matter. No jump occurs in this function.

### angular_diameter_distance_between_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `angular_diameter_distance_between`, in its order; `_propagate` takes the nine-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Curvature within two standard deviations of 0 warns. The order of the two redshifts does not matter. No jump occurs in this function.

### angular_diameter_distance_between_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `angular_diameter_distance_between`, in its order; `_propagate` takes the nine-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Curvature within two standard deviations of 0 warns. The order of the two redshifts does not matter. No jump occurs in this function.

### comoving_volume_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `comoving_volume`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Curvature within two standard deviations of 0 warns. No jump occurs in this function.

**Sources:** same method as `comoving_volume`.

**Sources:** same method as `comoving_volume`.

### comoving_volume_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `comoving_volume`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Curvature within two standard deviations of 0 warns. No jump occurs in this function.

### comoving_volume_between_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `comoving_volume_between`, in its order; `_propagate` takes the nine-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Curvature within two standard deviations of 0 warns. The order of the two redshifts does not matter. No jump occurs in this function.

### comoving_volume_between_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `comoving_volume_between`, in its order; `_propagate` takes the nine-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Curvature within two standard deviations of 0 warns. The order of the two redshifts does not matter. No jump occurs in this function.

### differential_comoving_volume_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `differential_comoving_volume`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Curvature within two standard deviations of 0 warns. No jump occurs in this function.

**Sources:** same method as `differential_comoving_volume`.

**Sources:** same method as `differential_comoving_volume`.

### differential_comoving_volume_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `differential_comoving_volume`, in its order; `_propagate` takes the eight-coordinate arrays and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A redshift within two standard deviations of 0 warns. Curvature within two standard deviations of 0 warns. No jump occurs in this function.

### power_spectrum_eh98_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `power_spectrum_eh98`, in its order; `_propagate` takes the thirteen-coordinate arrays (model, k, z, n_s, amplitude, omega_b, t_cmb) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A k within two standard deviations of 0, or an omega_b within two standard deviations of 0 or of om0, warns. At k = 0 with n_s at most 1 the slope is infinite, so the output is unavailable when k has a standard deviation. The growth factor needs t_cmb0 without uncertainty. No jump occurs in this function.

### power_spectrum_eh98_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `power_spectrum_eh98`, in its order; `_propagate` takes the thirteen-coordinate arrays (model, k, z, n_s, amplitude, omega_b, t_cmb) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A k within two standard deviations of 0, or an omega_b within two standard deviations of 0 or of om0, warns. At k = 0 with n_s at most 1 the slope is infinite, so the output is unavailable when k has a standard deviation. The growth factor needs t_cmb0 without uncertainty. No jump occurs in this function.

### sigma8_from_amplitude_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `sigma8_from_amplitude`, in its order; `_propagate` takes the eleven-coordinate arrays (model, n_s, amplitude, omega_b, t_cmb) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. An amplitude, omega_b or t_cmb within two standard deviations of 0 warns. An amplitude of 0 has no slope: the output is unavailable when it has a standard deviation. No jump occurs in this function.

### sigma8_from_amplitude_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `sigma8_from_amplitude`, in its order; `_propagate` takes the eleven-coordinate arrays (model, n_s, amplitude, omega_b, t_cmb) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. An amplitude, omega_b or t_cmb within two standard deviations of 0 warns. An amplitude of 0 has no slope: the output is unavailable when it has a standard deviation. No jump occurs in this function.

### amplitude_from_sigma8_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `amplitude_from_sigma8`, in its order; `_propagate` takes the eleven-coordinate arrays (model, n_s, sigma8, omega_b, t_cmb) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A sigma8, omega_b or t_cmb within two standard deviations of 0 warns. No jump occurs in this function.

### amplitude_from_sigma8_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `amplitude_from_sigma8`, in its order; `_propagate` takes the eleven-coordinate arrays (model, n_s, sigma8, omega_b, t_cmb) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A sigma8, omega_b or t_cmb within two standard deviations of 0 warns. No jump occurs in this function.

### sound_horizon_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `sound_horizon`, in its order; `_propagate` takes the nine-coordinate arrays (model, ob0, z) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. An ob0 within two standard deviations of 0 or of om0 warns, as does a redshift within two standard deviations of 0. No jump occurs in this function.

### sound_horizon_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `sound_horizon`, in its order; `_propagate` takes the nine-coordinate arrays (model, ob0, z) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. An ob0 within two standard deviations of 0 or of om0 warns, as does a redshift within two standard deviations of 0. No jump occurs in this function.

### transfer_eh98_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `transfer_eh98`, in its order; `_propagate` takes the five-coordinate arrays (k, omega_m, omega_b, h, t_cmb) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A k, omega_m, omega_b, h or t_cmb within two standard deviations of 0 warns. No jump occurs in this function.

**Sources:** same method as `transfer_eh98`.

**Sources:** same method as `transfer_eh98`.

### transfer_eh98_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `transfer_eh98`, in its order; `_propagate` takes the five-coordinate arrays (k, omega_m, omega_b, h, t_cmb) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A k, omega_m, omega_b, h or t_cmb within two standard deviations of 0 warns. No jump occurs in this function.

### transfer_eh98_nowiggle_u

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `transfer_eh98_nowiggle`, in its order; `_propagate` takes the five-coordinate arrays (k, omega_m, omega_b, h, t_cmb) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A k, omega_m, omega_b, h or t_cmb within two standard deviations of 0 warns. No jump occurs in this function.

**Sources:** same method as `transfer_eh98_nowiggle`.

**Sources:** same method as `transfer_eh98_nowiggle`.

### transfer_eh98_nowiggle_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `transfer_eh98_nowiggle`, in its order; `_propagate` takes the five-coordinate arrays (k, omega_m, omega_b, h, t_cmb) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A k, omega_m, omega_b, h or t_cmb within two standard deviations of 0 warns. No jump occurs in this function.

### hubble_distance_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `hubble_distance`, in its order; `_propagate` takes the seven-coordinate arrays (`h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns. No jump occurs in this function.

### hubble_time_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `hubble_time`, in its order; `_propagate` takes the seven-coordinate arrays (`h0`, `om0`, `ode0`, `t_cmb0`, `n_eff`, `w0`, `wa`) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input limit warns. No jump occurs in this function.

### recombination_redshift_hs96_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `recombination_redshift_hs96`, in its order; `_propagate` takes the two-coordinate arrays (`baryon_h2`, `matter_h2`) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input range warns. No jump occurs in this function.

**Sources:** same method as `recombination_redshift_hs96`.

### drag_redshift_eh98_propagate

**In plain words:** Tells you the value with its uncertainty.

**Inputs:** The measured inputs of `drag_redshift_eh98`, in its order; `_propagate` takes the two-coordinate arrays (`baryon_h2`, `matter_h2`) and optional correlations.
**Result:** The plain value and standard deviation, plus a warning; `_propagate` also returns every partial derivative.
**It fails when:** A nominal input fails the plain call, a standard deviation or correlation is invalid, or no finite uncertainty exists.
**Method:** Exact analytic first derivatives and covariance propagation. A two-standard-deviation interval leaving an input range warns. No jump occurs in this function.

**Sources:** same method as `drag_redshift_eh98`.

## Named parameter sets and observer conveniences (Rust)

### cosmology_set

**In plain words:** Gives you a published set of cosmological numbers by its key.

**Inputs:** `key`: the exact record key, for example `planck2018_ttteee_lowe_lensing`. `cosmology_set_keys()` lists the keys, newest paper first.

**Result:** A static reference to the `CosmologySet` (h0 in km/s/Mpc, densities as fractions of critical, each with its two 68 percent errors).

**It fails when:** the key is unknown (`InvalidInput`, name `key`).

**Example:** `let s = cosmology_set("planck2018_ttteee_lowe_lensing")?;` then `s.h0.value` is 67.36.

**Method:** A direct form of the definition, as described above.

**Sources:**  Method: docs/methods/parameter_sets.md#cosmology_set.
### cosmology_from_set

**In plain words:** Builds a flat Lambda model from a set, with the radiation that you give (`set.radiation()` or `Radiation::NONE`).

**Result:** A `Cosmology<f64>`. The dark energy density comes from the constructor and can differ a little from the printed one. Neutrino mass counts as matter at every redshift.

**It fails when:** `Cosmology::flat` fails.

**Example:** `let c = cosmology_from_set(s, s.radiation())?;`

**Inputs:** `c`, the model, and the arguments named in plain words above.

**Method:** A direct form of the definition, as described above.

**Sources:**  Method: docs/methods/parameter_sets.md#cosmology_from_set.
### measured_cosmology_from_set

**In plain words:** The same model as a `MeasuredCosmology`. The standard deviation of `h0` and `om0` is the larger of the two errors; the radiation inputs are exact. Correlations are ignored; use a `_propagate` form when you have the covariance.

**Example:** `let m = measured_cosmology_from_set(s, s.radiation())?;`

**Inputs:** `c`, the model, and the arguments named in plain words above.

**Result:** The value in the unit named above.

**It fails when:** an input is outside its stated range, or the result has no finite value.

**Method:** A direct form of the definition, as described above.

**Sources:**  Method: docs/methods/parameter_sets.md#measured_cosmology_from_set.
### proper_kpc_per_arcsec

**In plain words:** The length across the line of sight, in proper kpc, that one arcsecond covers at redshift `z`: `proper_kpc_per_arcmin` divided by 60.

**Inputs:** `c`, `z` (at least 0). **Fails when:** as `proper_kpc_per_arcmin`.

**Example:** `let k = proper_kpc_per_arcsec(&c, 0.5)?;`

**Result:** The value in the unit named above.

**It fails when:** an input is outside its stated range, or the result has no finite value.

**Method:** Proper kpc per arcminute divided by 60.

**Sources:**  Method: docs/methods/scale.md#proper_kpc_per_arcsec.
### lookback_time_between

**In plain words:** The time in Gyr from redshift `z2` to redshift `z1`, as one integral of dz / ((1+z) H(z)).

**Inputs:** `c`, `z1`, `z2` (both at least 0, `z2` at least `z1`). **Fails when:** an input is invalid or `z2 < z1`.

**Example:** `let t = lookback_time_between(&c, 0.5, 1.0)?;`

**Result:** The value in the unit named above.

**It fails when:** an input is outside its stated range, or the result has no finite value.

**Method:** One integral of dz / ((1+z) H(z)) from z1 to z2.

**Sources:** Hogg (1999), see-also, locator: Eq. (30), Sect. 10, p. 8 (the document integrates from z = 0; the code integrates between two redshifts); read directly. Method: docs/methods/time.md#lookback_time_between.
### survey_comoving_volume

**In plain words:** The comoving volume in Mpc^3 of a survey between `z1` and `z2` that covers `area_deg2` square degrees: `comoving_volume_between` times area over the whole sky (4 pi (180/pi)^2 square degrees).

**Inputs:** `c`, `z1`, `z2`, `area_deg2` (above 0, at most the whole sky). **Fails when:** an input is out of range.

**Example:** `let v = survey_comoving_volume(&c, 0.5, 1.0, 100.0)?;`

**Result:** The value in the unit named above.

**It fails when:** an input is outside its stated range, or the result has no finite value.

**Method:** Shell volume times area over the whole sky area.

**Sources:**  Method: docs/methods/volume.md#survey_comoving_volume.
### luminosity_erg_s

**In plain words:** The luminosity in erg/s from a flux in erg/s/cm^2: 4 pi D_L^2 F. For nu F_nu or lambda F_lambda it gives nu L_nu or lambda L_lambda at the rest frequency or wavelength. `f64` only.

**Inputs:** `c`, `z`, `flux_erg_s_cm2` (at least 0). **Fails when:** the flux is below 0 or not finite, or `z` is invalid.

**Example:** `let l = luminosity_erg_s(&c, 0.1, 1e-12)?;`

**Result:** The value in the unit named above.

**It fails when:** an input is outside its stated range, or the result has no finite value.

**Method:** 4 pi D_L^2 F with D_L from `luminosity_distance` in cm.

**Sources:**  Method: docs/methods/distance.md#luminosity_erg_s.
### flux_erg_s_cm2

**In plain words:** The inverse of `luminosity_erg_s`. `f64` only.

**Fails when:** the luminosity is below 0, or `z` is 0 (`NoValue`).

**Example:** `let f = flux_erg_s_cm2(&c, 0.1, l)?;`

**Inputs:** `c`, the model, and the arguments named in plain words above.

**Result:** The value in the unit named above.

**It fails when:** an input is outside its stated range, or the result has no finite value.

**Method:** L over 4 pi D_L^2 with D_L in cm.

**Sources:**  Method: docs/methods/distance.md#flux_erg_s_cm2.
### band_luminosity_erg_s

**In plain words:** The luminosity in a rest-frame energy band from the flux in the same observed band, for a photon spectrum proportional to E^(-Gamma): 4 pi D_L^2 F (1+z)^(Gamma - 2). `photon_index` has no default. `f64` only.

**Fails when:** an input is invalid or not finite.

**Example:** `let l = band_luminosity_erg_s(&c, 0.5, 1e-13, 1.8)?;`

**Inputs:** `c`, the model, and the arguments named in plain words above.

**Result:** The value in the unit named above.

**It fails when:** an input is outside its stated range, or the result has no finite value.

**Method:** 4 pi D_L^2 F (1+z)^(Gamma - 2).

**Sources:**  Method: docs/methods/distance.md#band_luminosity_erg_s.

### virial_overdensity_bn98

**In plain words:** Tells you how many times the critical density the mean density inside a just-collapsed halo is, at a redshift. Use it to pick the halo edge.

**Call:** `pub fn virial_overdensity_bn98<T: Float>(c: &Cosmology<T>, z: T) -> Result<T, Error>`

**Inputs:** c: Cosmology<T>; flat model with DarkEnergy::Lambda. z: redshift, finite, at least 0.

**Result:** The overdensity relative to the critical density at z (no unit). About 18 pi^2 for a flat matter-only model.

**It fails when:** z is invalid, or the model is not flat with a cosmological constant (Error::NoValue).

**Example:** `let v = virial_overdensity_bn98(&model, 0.0)?;`

**Method:** The Bryan and Norman (1998) fit 18 pi^2 + 82 x - 39 x^2, with x = omega_matter(c, z) - 1.

**Sources:** Bryan (1998), formula, locator: Eq. 6; read directly. Method: docs/methods/halo.md#virial_overdensity_bn98.

### halo_radius_kpc

**In plain words:** Tells you the radius of a halo of a given mass, in kpc. Use it to size a halo from its mass.

**Call:** `pub fn halo_radius_kpc<T: Float>(c: &Cosmology<T>, z: T, mass_msun: T, overdensity: T) -> Result<T, Error>`

**Inputs:** c: model. z: redshift. mass_msun: mass in solar masses, above 0. overdensity: relative to the critical density at z, above 0.

**Result:** The proper radius in kpc.

**It fails when:** an input is invalid, or the result is not finite.

**Example:** `let v = halo_radius_kpc(&model, 0.0, 1e12, 200.0)?;`

**Method:** The mean density inside R is overdensity times the critical density, so R^3 = 2 G M / (overdensity H(z)^2).

**Sources:** Iau (2015), constants, locator: missing; not read. Method: docs/methods/halo.md#halo_radius_kpc. Not complete: The number G M_sun (IAU 2015 B3) was not read..

### halo_mass_msun

**In plain words:** Tells you the mass of a halo of a given radius, in solar masses. Use it to weigh a halo from its size.

**Call:** `pub fn halo_mass_msun<T: Float>(c: &Cosmology<T>, z: T, radius_kpc: T, overdensity: T) -> Result<T, Error>`

**Inputs:** c: model. z: redshift. radius_kpc: proper radius in kpc, above 0. overdensity: relative to the critical density at z, above 0.

**Result:** The mass in solar masses.

**It fails when:** an input is invalid, or the result is not finite.

**Example:** `let v = halo_mass_msun(&model, 0.0, 200.0, 200.0)?;`

**Method:** The inverse of halo_radius_kpc: M = overdensity H(z)^2 R^3 / (2 G).

**Sources:** Iau (2015), constants, locator: missing; not read. Method: docs/methods/halo.md#halo_mass_msun. Not complete: The number G M_sun (IAU 2015 B3) was not read..

### nfw_density_msun_kpc3

**In plain words:** Tells you how dense a dark matter halo is at a distance from its centre. Use it for the radial density of an NFW halo.

**Call:** `pub fn nfw_density_msun_kpc3<T: Float>(mass_msun: T, radius_kpc: T, concentration: T, r_kpc: T) -> Result<T, Error>`

**Inputs:** mass_msun: mass inside radius_kpc, above 0. radius_kpc: halo radius, above 0. concentration: R / r_s, above 0. r_kpc: distance from the centre, above 0.

**Result:** The density in solar masses per kpc^3.

**It fails when:** an input is invalid, or r_kpc is 0.

**Example:** `let v = nfw_density_msun_kpc3(1e12, 200.0, 10.0, 20.0)?;`

**Method:** The Navarro, Frenk and White (1997) profile: M / (4 pi r_s^3 m(C)) / (y (1+y)^2), with m(x) = ln(1+x) - x/(1+x) and y = r / r_s.

**Sources:** Navarro (1997), formula, locator: Eqs. 1 and 2; read directly. Method: docs/methods/halo.md#nfw_density_msun_kpc3.

### nfw_enclosed_mass_msun

**In plain words:** Tells you how much mass of an NFW halo lies inside a distance from its centre.

**Call:** `pub fn nfw_enclosed_mass_msun<T: Float>(mass_msun: T, radius_kpc: T, concentration: T, r_kpc: T) -> Result<T, Error>`

**Inputs:** mass_msun, radius_kpc, concentration: as for nfw_density_msun_kpc3, all above 0. r_kpc: distance, at least 0.

**Result:** The enclosed mass in solar masses; 0 at r_kpc = 0.

**It fails when:** an input is invalid.

**Example:** `let v = nfw_enclosed_mass_msun(1e12, 200.0, 10.0, 20.0)?;`

**Method:** M m(y) / m(C), with m(x) = ln(1+x) - x/(1+x); a series is used for small x.

**Sources:** Navarro (1997), see-also, locator: Eqs. 1 and 2; read directly. Method: docs/methods/halo.md#nfw_enclosed_mass_msun.

### nfw_circular_velocity_km_s

**In plain words:** Tells you how fast a body orbits in an NFW halo at a distance from its centre, in km/s.

**Call:** `pub fn nfw_circular_velocity_km_s<T: Float>(mass_msun: T, radius_kpc: T, concentration: T, r_kpc: T) -> Result<T, Error>`

**Inputs:** mass_msun, radius_kpc, concentration: above 0. r_kpc: distance, at least 0.

**Result:** The circular speed in km/s; 0 at r_kpc = 0.

**It fails when:** an input is invalid.

**Example:** `let v = nfw_circular_velocity_km_s(1e12, 200.0, 10.0, 20.0)?;`

**Method:** sqrt(G M(<r) / r) with the enclosed mass of nfw_enclosed_mass_msun.

**Sources:** Iau (2015), constants, locator: missing; not read. Method: docs/methods/halo.md#nfw_circular_velocity_km_s. Not complete: The number G M_sun (IAU 2015 B3) was not read..

### nfw_potential_km2_s2

**In plain words:** Tells you the gravity potential of an NFW halo at a distance from its centre, in km^2/s^2.

**Call:** `pub fn nfw_potential_km2_s2<T: Float>(mass_msun: T, radius_kpc: T, concentration: T, r_kpc: T) -> Result<T, Error>`

**Inputs:** mass_msun, radius_kpc, concentration: above 0. r_kpc: distance, at least 0.

**Result:** The potential in km^2/s^2, negative; at r_kpc = 0 the limit -G M / (r_s m(C)).

**It fails when:** an input is invalid.

**Example:** `let v = nfw_potential_km2_s2(1e12, 200.0, 10.0, 20.0)?;`

**Method:** -(G M / (r_s m(C))) ln(1+y) / y, with y = r / r_s.

**Sources:** Iau (2015), constants, locator: missing; not read. Method: docs/methods/halo.md#nfw_potential_km2_s2. Not complete: The number G M_sun (IAU 2015 B3) was not read..

### nfw_convert_concentration

**In plain words:** Tells you the concentration of a halo when you measure its edge at a different overdensity.

**Call:** `pub fn nfw_convert_concentration<T: Float>(concentration: T, overdensity_from: T, overdensity_to: T) -> Result<T, Error>`

**Inputs:** concentration: above 0. overdensity_from, overdensity_to: both relative to the same density, above 0.

**Result:** The new concentration C2 (no unit). The new radius is R C2 / C, and the new mass is nfw_enclosed_mass_msun at that radius.

**It fails when:** an input is invalid, or no solution is found within the step limit.

**Example:** `let v = nfw_convert_concentration(5.0, 200.0, 500.0)?;`

**Method:** Solves (m(C2)/C2^3) / overdensity_to = (m(C)/C^3) / overdensity_from by bracketing and bisection; m(x)/x^3 falls for all x, so there is one solution.

**Sources:** Navarro (1997), see-also, locator: Eqs. 1 and 2; read directly. Method: docs/methods/halo.md#nfw_convert_concentration.

### halo_concentration

**In plain words:** Tells you the typical concentration of a halo of a given mass and redshift, from a named published relation.

**Call:** `pub fn halo_concentration<T: Float>(relation: &ConcentrationRelation, mass_msun_per_h: T, z: T) -> Result<T, Error>`

**Inputs:** relation: a ConcentrationRelation, for example from concentration_relation("duttonmaccio2014_nfw_200c"). mass_msun_per_h: mass in solar masses per h, above 0. z: at least 0.

**Result:** The median NFW concentration (no unit). Outside the redshift range of the set it gives the value of the equation.

**It fails when:** an input is invalid, or the result is not finite.

**Example:** `let v = halo_concentration(relation, 1e12, 0.0)?;`

**Method:** The power law c = A (M/M_pivot)^B (1+z)^D or the log-linear form log10 c = a(z) + b(z) log10(M/M_pivot) of the set.

**Sources:** Duffy (2008), constants, locator: Table 1; read directly.; Dutton (2014), formula, locator: Eqs. 8-13; read directly. Method: docs/methods/halo_relations.md#halo_concentration.

### halo_multiplicity

**In plain words:** Tells you the share of mass in halos of a given size, from a named published mass function fit.

**Call:** `pub fn halo_multiplicity<T: Float>(set: &MultiplicitySet, sigma: T, z: T) -> Result<T, Error>`

**Inputs:** set: a MultiplicitySet, for example from multiplicity_set("tinker2008_table2_delta200"). sigma: linear rms density fluctuation, above 0. z: at least 0.

**Result:** The multiplicity f(sigma) (no unit).

**It fails when:** an input is invalid, or the result is not finite.

**Example:** `let v = halo_multiplicity(set, 0.8, 0.0)?;`

**Method:** f(sigma) = A(z) ((sigma/b(z))^(-a(z)) + 1) exp(-c(z)/sigma^2), each coefficient scaled by its power of (1+z).

**Sources:** Tinker (2008), formula, locator: Table 2 and Eqs. 2, 3, 5-8; read directly. Method: docs/methods/halo_relations.md#halo_multiplicity.

## Excel: results with standard deviations

The Excel add-in (`excel-xll`) has a `_U` function beside each plain function. A plain call is `=COSMO.LUMINOSITY_DISTANCE(c, 1)`. A call with an uncertainty is `=COSMO.LUMINOSITY_DISTANCE_U(c, 1, c_sd, 0.01)`: it gives the value, its standard deviation and a note. The value is the same number as the plain call. See the [Excel XLL page](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel-xll.md).
## Settings

The Rust module `settings` holds the numbers and choices of a calculation in one record, with `.yml` and `.env` config text. It has `cosmology`, `measured_cosmology` and the `_with` functions (`comoving_distance_with`, `luminosity_distance_with`, `angular_diameter_distance_with`, `distance_modulus_with`, `lookback_time_with`, `age_with`, `proper_kpc_per_arcsec_with`, `luminosity_erg_s_with`, `halo_radius_kpc_with`, `halo_mass_msun_with`, `halo_concentration_with`, `halo_multiplicity_with`). See [settings](settings.md).

**In C and Python:** the C library has the settings as an opaque block of the caller: `rm_cosmo_settings_size`, `rm_cosmo_settings_align`, `rm_cosmo_settings_default`, `get`, `set`, `set_with_sd`, `set_named`, `apply_yaml`, `apply_env_text`, `apply_env_var`, `yaml`, `fingerprint`, `validate` and `info`, and one function for each `_with` function (see `docs/c-api.md`). The Python package has the class `Settings` (`from_file`, `from_env`, `yaml`, `fingerprint`, `describe`), the function `load_env_file`, the module object `settings` and the argument `settings=` on each function that has a `_with` form. The Python package reads the file that `RICEMATH_CONFIG` names and the variables `RICEMATH_COSMO_*` at the first use, and searches no folder. The order is defaults, file, environment, program, argument.

**In R, Perl, Java, C# and MATLAB/Octave:** each package has a settings type (default, from file, from environment, get, set, set_named, written text, fingerprint, describe) on the settings calls of the C library, and an optional settings argument on each function that has a `_with` form. They read the file that `RICEMATH_CONFIG` names and the variables `RICEMATH_COSMO_*`, and search no folder. The order is defaults, file, environment, program, argument. A call without the argument keeps its bits. Excel, Fortran and COBOL have no settings.

## Number types

Each function `name` takes `f64`. The form `name_f32` takes `f32` and rounds its result one time. The form `name_u` takes measured numbers: each measured input is a value with its std_dev, and the result is the value with its std_dev. The form `name_ratio` takes integers and exact ratios.

The result of `name_ratio` is an exact ratio only when the list gives a formula for the function, which is a calculation of `+`, `-`, `*`, `/` and whole powers with no cases. For the other functions, `name_ratio` computes the `f64` result and rounds it one time. An integer of 64 bits that `f64` cannot hold, such as `9007199254740993`, is an error in `name_ratio`; `f64` holds the integers up to `9007199254740992` exactly.

The list of all number forms is in `docs/number-forms.tsv`. It has one row for each function and says which forms exist, and why a form is missing.

Examples, for a flat model with `h0` = 70 and a matter share of 0.3 (no radiation), at redshift 1:

- `proper_kpc_per_arcmin(&model, 1.0)` gives `480.5` (`f64`).
- `proper_kpc_per_arcmin_f32(&model, 1.0)` gives `480.5` (`f32`, rounded one time).
- `proper_kpc_per_arcmin_u(&measured_model, measured_z)` gives the value with its std_dev, in kpc.
- `proper_kpc_per_arcmin_ratio(&model, (1, 1))` gives `480.5`, rounded one time from the `f64` result, because this function has no formula in the list.
