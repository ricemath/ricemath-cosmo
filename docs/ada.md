# ricemath-cosmo, for Ada

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cosmo/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-cosmo/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-cosmo/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cosmo/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-cosmo/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cosmo/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cosmo/blob/main/docs/pages/under-construction.md#vb)

`ricemath-cosmo` is a library that does the maths of the expanding universe. You give it a model of the universe and the redshift of a far object. It tells you how far away the object is, how old its light is and how big it looks.

This page is for the Ada package `Ricemath_Cosmo`. It is a native Ada 2022 port of the Rust library. It has the same 31 functions, and a few more that the Rust modules have.

Words used on this page:

- **Redshift (`Z`)**: a number that tells how much the light of an object is stretched. A larger redshift means a farther and older object.
- **Mpc**: a megaparsec, a length of about 3.26 million light-years.
- **Gyr**: a gigayear, one billion years.
- **Hubble constant (`H0`)**: the expansion rate of the universe today, in km/s for each Mpc of distance.
- **Matter share (`Om0`)**: the part of the total density of the universe that is matter.

## Install

The library is not in the Alire index yet. Make a copy of this repository. Then use one of these two ways.

With Alire, add the crate `ricemath_cosmo` (the name in `ada/alire.toml`) from the copy:

```text
alr with ricemath_cosmo --use=<path of the copy>/ada
```

Or put this line in your project file, with the right path, and build with `gprbuild`:

```text
with "path/to/ricemath-cosmo/ada/ricemath_cosmo.gpr";
```

- You need a GNAT compiler for Ada 2022 (GNAT 13 or newer) and `gprbuild`.
- The library has no other dependency.
- The library is generic over the float type. You make a package for `Float` or for `Long_Float`. Use `Long_Float` for the best accuracy.

## Quick start

This program prints two distances, and then it shows an error. The model is flat, with `H0` 70 and `Om0` 0.3. The same code is in `ada/examples/quick_start.adb`.

```ada
with Ada.Text_IO;
with Ricemath_Cosmo;
with Ricemath_Cosmo.Model;
with Ricemath_Cosmo.Distance;

procedure Quick_Start is
   package M is new Ricemath_Cosmo.Model (Long_Float);
   package D is new Ricemath_Cosmo.Distance (M);
   use M.Types;

   Made : constant M.Model_Result :=
     M.Create
       (H0   => 70.0,
        Om0  => 0.3,
        Ode0 => 0.0,
        De   => (Kind => Ricemath_Cosmo.Lambda),
        Rad  => Radiation_None,
        Flat => True);

   procedure Show (Label : String; R : Result) is
   begin
      if R.Ok then
         Ada.Text_IO.Put_Line (Label & Long_Float'Image (R.Value));
      else
         Ada.Text_IO.Put_Line (Label & " error: " & Ricemath_Cosmo.Message (R.Err));
      end if;
   end Show;
begin
   Show ("luminosity distance at z = 1:", D.Luminosity_Distance (Made.Value, 1.0));
   Show ("comoving distance at z = 2:", D.Comoving_Distance (Made.Value, 2.0));
   Show ("comoving distance at z = -1:", D.Comoving_Distance (Made.Value, -1.0));
end Quick_Start;
```

The output is:

```text
luminosity distance at z = 1: 6.60765761177494E+03
comoving distance at z = 2: 5.17986207440937E+03
comoving distance at z = -1: error: invalid input z: must be at least 0
```

To build and run it from a clone:

```text
gprbuild -P ada/examples/examples.gpr
target/ada/bin/quick_start
```

## How to call a function

Each unit of the library is a generic package. You instantiate `Model` first with a float type. Then you instantiate each other unit with that model:

```ada
package M is new Ricemath_Cosmo.Model (Long_Float);
package D is new Ricemath_Cosmo.Distance (M);
```

Every function takes the model `C` and returns a `Result`. A `Result` has a Boolean `Ok`. When `Ok` is true, read `Value`. When `Ok` is false, read `Err`, and use `Ricemath_Cosmo.Message (Err)` for its text. Functions do not raise exceptions for bad input.

In the examples, `Made` is the model from `Create`, and `P` is the instance of the unit that has the function.

The units are those of the Rust crate: km/s/Mpc for `H0`, Mpc for distances, Gyr for times, kg/m^3 for densities, and kpc/arcmin for angular scales.

### Create

**In plain words:** Makes a model of the universe from its settings. You pass the model to every other function.

**Inputs:**

- `H0`: the Hubble constant in km/s/Mpc. Finite and above 0.
- `Om0`: the matter share today, no unit.
- `Ode0`: the dark energy share today, no unit. A flat model ignores it and works it out.
- `De`: the dark energy kind: `Lambda`, `Constant_W` (with `W`) or `W0_Wa` (with `W0` and `Wa`).
- `Rad`: the radiation, `Radiation_None` or a record with `T_Cmb0` in K and `N_Eff`.
- `Flat`: true for a flat model.

**Result:** A `Model_Result`. When `Ok` is true, `Value` is the model `Cosmology`.

**It fails when:** An input is not finite or is outside its range. `Err` is `Invalid_Input` and names the first bad input.

**Example:**

```ada
Made : constant M.Model_Result :=
  M.Create (70.0, 0.3, 0.0, (Kind => Ricemath_Cosmo.Lambda), Radiation_None, True);
```

## Uncertain inputs

Each unit `Ricemath_Cosmo.Uncertain_*` is a generic package beside the plain one. It has the same function names. A measured input is `(Value => ..., Std_Dev => ...)`; the result has the value, the standard deviation, the gradient and a note. The plain call is unchanged. Units: `Uncertain_Density`, `Uncertain_Distance`, `Uncertain_Scale` (distance modulus, kpc per arcmin, particle horizon, comoving volume), `Uncertain_Inverse` (the `Redshift_At_...` functions and the `..._Between` functions) `Uncertain_Fits` (`Hubble_Time`, `Hubble_Distance`, `Recombination_Redshift_Hs96`, `Drag_Redshift_Eh98`) and `Uncertain_Spectrum` (`Growth_Factor`, `Growth_Rate`, `Sound_Horizon`, `Transfer_Eh98`, `Transfer_Eh98_Nowiggle`, `Power_Spectrum_Eh98`, `Sigma8_From_Amplitude`, `Amplitude_From_Sigma8`). In `Uncertain_Spectrum` the gradient is a central difference of the plain function; the model is exact.

Plain call and call with an uncertainty, for `Comoving_Kpc_Per_Arcmin` at redshift 0.5:

```ada
package M  is new Ricemath_Cosmo.Model (Long_Float);
package U  is new Ricemath_Cosmo.Uncertain (M);
package UD is new Ricemath_Cosmo.Uncertain_Density (M, U);
package UX is new Ricemath_Cosmo.Uncertain_Distance (M, U, UD);
package US is new Ricemath_Cosmo.Uncertain_Scale (M, U, UD, UX);
package Sc is new Ricemath_Cosmo.Scale (M);
--  plain:
R1 : constant M.Types.Result := Sc.Comoving_Kpc_Per_Arcmin (C, 0.5);
--  with an uncertainty of 0.01 in z; R2.Out_Put.Std_Dev is the result:
R2 : constant U.Measured_Result :=
  US.Comoving_Kpc_Per_Arcmin (C, (Value => 0.5, Std_Dev => 0.01));
```

Plain call and call with an uncertainty for `Growth_Factor` at redshift 0.5:

```ada
package USp is new Ricemath_Cosmo.Uncertain_Spectrum (M, U);
package Dn  is new Ricemath_Cosmo.Density (M);
--  plain:
G1 : constant M.Types.Result := Dn.Growth_Factor (C, 0.5);
--  with an uncertainty of 0.05 in z:
G2 : constant U.Measured_Result :=
  USp.Growth_Factor (C, (Value => 0.5, Std_Dev => 0.05));
```

`tests/ada_uncertain_coverage.rs` fails when a function that has a `_u` or `_propagate` form in the C header has no Ada form.

## Functions

### Omega_Matter

**In plain words:** Tells you what share of the total density is matter at a redshift. Use it to see when matter ruled the universe.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `Z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit.

**It fails when:** `Z` is not finite or is below 0. Or the total density is not above 0 at this `Z`.

**Call:**

```ada
Omega_Matter (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Omega_Matter (Made.Value, 1.0);
```

### Omega_Dark_Energy

**In plain words:** Tells you what share of the total density is dark energy at a redshift. Use it to see when dark energy began to matter.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `Z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit.

**It fails when:** `Z` is not finite or is below 0. Or the total density is not above 0 at this `Z`.

**Call:**

```ada
Omega_Dark_Energy (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Omega_Dark_Energy (Made.Value, 1.0);
```

### Omega_Photon

**In plain words:** Tells you what share of the total density is light from the cosmic microwave background at a redshift. Use it for the early universe.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `Z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit. It is 0 for a model with no radiation.

**It fails when:** `Z` is not finite or is below 0. Or the total density is not above 0 at this `Z`.

**Call:**

```ada
Omega_Photon (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Omega_Photon (Made.Value, 1.0);
```

### Omega_Neutrino

**In plain words:** Tells you what share of the total density is neutrinos at a redshift. Neutrinos are very light particles. Use it for the early universe.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `Z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit. It is 0 for a model with no radiation.

**It fails when:** `Z` is not finite or is below 0. Or the total density is not above 0 at this `Z`.

**Call:**

```ada
Omega_Neutrino (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Omega_Neutrino (Made.Value, 1.0);
```

### Omega_Curvature

**In plain words:** Tells you what share of the total density comes from the bend of space at a redshift. It is 0 for a flat universe.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `Z`: the redshift, no unit. Finite and at least 0.

**Result:** A fraction with no unit. It is above 0 for an open model and below 0 for a closed model.

**It fails when:** `Z` is not finite or is below 0. Or the total density is not above 0 at this `Z`.

**Call:**

```ada
Omega_Curvature (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Omega_Curvature (Made.Value, 1.0);
```

### Critical_Density

**In plain words:** Tells you how much mass in each cubic metre makes the universe exactly flat, at a redshift. Use it to turn density fractions into real densities.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `Z`: the redshift, no unit. Finite and at least 0.

**Result:** The critical density in kg/m^3.

**It fails when:** `Z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `Z`, or the result does not fit in the number type.

**Call:**

```ada
Critical_Density (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Critical_Density (Made.Value, 1.0);
```

### Dark_Energy_Density_Scale

**In plain words:** Tells you how much the dark energy density changed since today, at a redshift. Use it to compare dark energy models.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `Z`: the redshift, no unit. Finite and at least 0.

**Result:** A number with no unit. It is 1 at redshift 0, and always 1 for a cosmological constant.

**It fails when:** `Z` is not finite or is below 0. Or the result does not fit in the number type.

**Call:**

```ada
Dark_Energy_Density_Scale (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Dark_Energy_Density_Scale (Made.Value, 1.0);
```

### Dark_Energy_W

**In plain words:** Tells you the pressure ratio of dark energy at a redshift. This ratio is called `w`. Use it to see how a dark energy model changes with time.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `Z`: the redshift, no unit. Finite and at least 0.

**Result:** The value of `w`, with no unit. It is -1 for a cosmological constant.

**It fails when:** `Z` is not finite or is below 0.

**Call:**

```ada
Dark_Energy_W (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Dark_Energy_W (Made.Value, 1.0);
```

### Growth_Factor

**In plain words:** Tells you how much matter clumps have grown at a redshift, compared with today. Use it for the growth of structure.

**Inputs:**

- `C`: the model, made with `Create`.

- the other parameters as in the call below. Redshifts have no unit.

**Result:** A number with no unit. It is 1 at redshift 0.

**It fails when:** `Z` is not finite or is below 0, or the model is not a Lambda model with matter and no radiation, or the integral has no finite value.

**Call:**

```ada
Growth_Factor (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Growth_Factor (Made.Value, 1.0);
```

### Growth_Rate

**In plain words:** Tells you how fast matter clumps grow at a redshift. Use it with the growth factor.

**Inputs:**

- `C`: the model, made with `Create`.

- the other parameters as in the call below. Redshifts have no unit.

**Result:** A number with no unit.

**It fails when:** The same causes as `Growth_Factor`.

**Call:**

```ada
Growth_Rate (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Growth_Rate (Made.Value, 1.0);
```

### Comoving_Distance

**In plain words:** Tells you how far away an object is today, along the line of sight, when you know its redshift. Use it for maps of galaxies.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `Z`: the redshift, no unit. Finite and at least 0.

**Result:** The comoving distance in Mpc.

**It fails when:** `Z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `Z`, or the result does not fit in the number type.

**Call:**

```ada
Comoving_Distance (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Comoving_Distance (Made.Value, 1.0);
```

### Luminosity_Distance

**In plain words:** Tells you the distance that links how bright an object looks to how bright it really is. Use it for supernovae and other standard candles.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `Z`: the redshift, no unit. Finite and at least 0.

**Result:** The luminosity distance in Mpc.

**It fails when:** `Z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `Z`, or the result does not fit in the number type.

**Call:**

```ada
Luminosity_Distance (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Luminosity_Distance (Made.Value, 1.0);
```

### Angular_Diameter_Distance

**In plain words:** Tells you the distance that links the size of an object to the angle it covers in the sky. Use it to find the real size of a galaxy or a cluster.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `Z`: the redshift, no unit. Finite and at least 0.

**Result:** The angular diameter distance in Mpc.

**It fails when:** `Z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `Z`, or the result does not fit in the number type.

**Call:**

```ada
Angular_Diameter_Distance (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Angular_Diameter_Distance (Made.Value, 1.0);
```

### Transverse_Comoving_Distance

**In plain words:** Tells you the distance to use to convert an angle on the sky into a length across the line of sight, today. It differs from the line-of-sight distance only in a curved universe.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `Z`: the redshift, no unit. Finite and at least 0.

**Result:** The transverse comoving distance in Mpc.

**It fails when:** `Z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `Z`, or the result does not fit in the number type.

**Call:**

```ada
Transverse_Comoving_Distance (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Transverse_Comoving_Distance (Made.Value, 1.0);
```

### E_Function

**In plain words:** Tells you how fast the universe expands at a redshift, compared with now. Use it when you need the expansion rate as a plain ratio.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `Z`: the redshift, no unit. Finite and at least 0.

**Result:** A number with no unit. It is 1 at redshift 0 and grows with `Z`.

**It fails when:** `Z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `Z`, or the result does not fit in the number type.

**Call:**

```ada
E_Function (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.E_Function (Made.Value, 1.0);
```

### Inv_E_Function

**In plain words:** Tells you the inverse of the expansion ratio at a redshift. Use it when you build your own distance or time integral.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `Z`: the redshift, no unit. Finite and at least 0.

**Result:** A number with no unit. It is 1 at redshift 0 and falls with `Z`.

**It fails when:** `Z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `Z`, or the result does not fit in the number type.

**Call:**

```ada
Inv_E_Function (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Inv_E_Function (Made.Value, 1.0);
```

### Hubble_Parameter

**In plain words:** Tells you how fast space expands at a redshift, in km/s for each Mpc of distance. Use it when you need the real expansion rate, not a ratio.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `Z`: the redshift, no unit. Finite and at least 0.

**Result:** The Hubble parameter in km/s/Mpc.

**It fails when:** `Z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `Z`, or the result does not fit in the number type.

**Call:**

```ada
Hubble_Parameter (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Hubble_Parameter (Made.Value, 1.0);
```

### Redshift_At_Comoving_Distance

**In plain words:** Tells you the redshift of an object, when you know its comoving distance. Use it to turn a map position into a redshift.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `V`: the comoving distance in Mpc. Finite and at least 0.

**Result:** The redshift, no unit.

**It fails when:** `V` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Call:**

```ada
Redshift_At_Comoving_Distance (C : Cosmology; V : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Redshift_At_Comoving_Distance (Made.Value, 2.0);
```

### Redshift_At_Luminosity_Distance

**In plain words:** Tells you the redshift of an object, when you know its luminosity distance. Use it when you measure how bright a standard candle is.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `V`: the luminosity distance in Mpc. Finite and at least 0.

**Result:** The redshift, no unit.

**It fails when:** `V` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Call:**

```ada
Redshift_At_Luminosity_Distance (C : Cosmology; V : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Redshift_At_Luminosity_Distance (Made.Value, 2.0);
```

### Redshift_At_Distance_Modulus

**In plain words:** Tells you the redshift of an object, when you know its distance modulus. Use it for supernova magnitudes.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `V`: the distance modulus in magnitudes. Finite.

**Result:** The redshift, no unit.

**It fails when:** `V` is not finite, or the distance it gives is not a finite number, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Call:**

```ada
Redshift_At_Distance_Modulus (C : Cosmology; V : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Redshift_At_Distance_Modulus (Made.Value, 2.0);
```

### Redshift_At_Lookback_Time

**In plain words:** Tells you the redshift of an object, when you know how long ago its light left. Use it to turn a time into a redshift.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `V`: the lookback time in Gyr. Finite and at least 0.

**Result:** The redshift, no unit.

**It fails when:** `V` is not finite or is below 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Call:**

```ada
Redshift_At_Lookback_Time (C : Cosmology; V : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Redshift_At_Lookback_Time (Made.Value, 2.0);
```

### Redshift_At_Age

**In plain words:** Tells you the redshift at which the universe had a given age. Use it to ask what redshift matches a time after the start.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `V`: the age in Gyr. Finite and above 0.

**Result:** The redshift, no unit.

**It fails when:** `V` is not finite or is not above 0, or the target is below the value at redshift 0, or above the value at the search limit, or the search does not finish in 200 steps.

**Call:**

```ada
Redshift_At_Age (C : Cosmology; V : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Redshift_At_Age (Made.Value, 2.0);
```

### Distance_Modulus

**In plain words:** Tells you the difference between how bright an object looks and how bright it really is, in magnitudes. Use it to compare supernova data with a model.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `Z`: the redshift, no unit. Finite and at least 0.

**Result:** The distance modulus in magnitudes.

**It fails when:** `Z` is not finite or is below 0. Or the luminosity distance is 0, which happens at `Z` = 0. Or `E(z)` squared is not above 0 at this `Z`, or the result does not fit in the number type.

**Call:**

```ada
Distance_Modulus (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Distance_Modulus (Made.Value, 1.0);
```

### Proper_Kpc_Per_Arcmin

**In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, as the object was when its light left. Use it to turn an angle on an image into a real size.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `Z`: the redshift, no unit. Finite and at least 0.

**Result:** A length in kpc for each arcminute, at the time of emission.

**It fails when:** `Z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `Z`, or the result does not fit in the number type.

**Call:**

```ada
Proper_Kpc_Per_Arcmin (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Proper_Kpc_Per_Arcmin (Made.Value, 1.0);
```

### Comoving_Kpc_Per_Arcmin

**In plain words:** Tells you how many kiloparsecs one arcminute covers in the sky at a redshift, measured as today. Use it for maps in comoving units.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `Z`: the redshift, no unit. Finite and at least 0.

**Result:** A length in comoving kpc for each arcminute.

**It fails when:** `Z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `Z`, or the result does not fit in the number type.

**Call:**

```ada
Comoving_Kpc_Per_Arcmin (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Comoving_Kpc_Per_Arcmin (Made.Value, 1.0);
```

### Hubble_Time

**In plain words:** Tells you the basic time scale of the model: one divided by the Hubble constant. It is about the age of the universe.

**Inputs:**

- `C`: the universe model, made with `Create`.

**Result:** The Hubble time in Gyr (one Gyr is one billion years).

**It fails when:** It does not fail. The model is checked when you make it.

**Call:**

```ada
Hubble_Time (C : Cosmology) return Real
```

**Example:**

```ada
R : constant Real := P.Hubble_Time (Made.Value);
```

### Lookback_Time

**In plain words:** Tells you how long ago the light of an object left it, when you know its redshift. Use it to say how old the light is.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `Z`: the redshift, no unit. Finite and at least 0.

**Result:** The lookback time in Gyr.

**It fails when:** `Z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `Z`, or the result does not fit in the number type.

**Call:**

```ada
Lookback_Time (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Lookback_Time (Made.Value, 1.0);
```

### Age

**In plain words:** Tells you how old the universe was when the light of an object left it. Use it to date events in the history of the universe.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `Z`: the redshift, no unit. Finite and at least 0.

**Result:** The age in Gyr.

**It fails when:** `Z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `Z`, or the result does not fit in the number type.

**Call:**

```ada
Age (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Age (Made.Value, 1.0);
```

### Hubble_Distance

**In plain words:** Tells you the basic length scale of the model: the speed of light divided by the Hubble constant. Use it as a quick scale for distances.

**Inputs:**

- `C`: the universe model, made with `Create`.

**Result:** The Hubble distance in Mpc.

**It fails when:** It does not fail. The model is checked when you make it.

**Call:**

```ada
Hubble_Distance (C : Cosmology) return Real
```

**Example:**

```ada
R : constant Real := P.Hubble_Distance (Made.Value);
```

### Transverse_Comoving_Distance

**In plain words:** Tells you the distance to use to convert an angle on the sky into a length across the line of sight, today. It differs from the line-of-sight distance only in a curved universe.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `Z`: the redshift, no unit. Finite and at least 0.

**Result:** The transverse comoving distance in Mpc.

**It fails when:** `Z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `Z`, or the result does not fit in the number type.

**Call:**

```ada
Transverse_Comoving_Distance (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Transverse_Comoving_Distance (Made.Value, 1.0);
```

### Comoving_Distance_Between

**In plain words:** Tells you how far apart two objects are along the line of sight, when you know both redshifts.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `Z1` and `Z2`: two redshifts, no unit. Both finite and at least 0. `Z2` must be at least `Z1`.

**Result:** The comoving distance between the two redshifts in Mpc.

**It fails when:** `Z1` or `Z2` is not finite or is below 0, or `Z2` is below `Z1`. Or `E(z)` squared is not above 0 at this `Z`, or the result does not fit in the number type.

**Call:**

```ada
Comoving_Distance_Between (C : Cosmology; Z1, Z2 : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Comoving_Distance_Between (Made.Value, 1.0, 2.0);
```

### Angular_Diameter_Distance_Between

**In plain words:** Tells you the distance that links size and angle for an object at `z2` seen from an observer at `z1`. Use it for gravitational lenses.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `Z1` and `Z2`: two redshifts, no unit. Both finite and at least 0. `Z2` must be at least `Z1`.

**Result:** The angular diameter distance in Mpc.

**It fails when:** `Z1` or `Z2` is not finite or is below 0, or `Z2` is below `Z1`. Or `E(z)` squared is not above 0 at this `Z`, or the result does not fit in the number type.

**Call:**

```ada
Angular_Diameter_Distance_Between (C : Cosmology; Z1, Z2 : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Angular_Diameter_Distance_Between (Made.Value, 1.0, 2.0);
```

### Particle_Horizon

**In plain words:** Tells you the farthest distance that light could have travelled since the start, as seen at a redshift.

**Inputs:**

- `C`: the model, made with `Create`.

- the other parameters as in the call below. Redshifts have no unit.

**Result:** The comoving distance in Mpc.

**It fails when:** `Z` is not finite or is below 0, or the integral has no finite value.

**Call:**

```ada
Particle_Horizon (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Particle_Horizon (Made.Value, 1.0);
```

### Sound_Horizon

**In plain words:** Tells you how far a sound wave could travel in the early universe, up to a redshift. Use it as a ruler for the sky.

**Inputs:**

- `C`: the model, made with `Create`.

- the other parameters as in the call below. Redshifts have no unit.

**Result:** The comoving distance in Mpc.

**It fails when:** `Ob0` is not valid or is above `Om0`, or `Z` is not valid, or the model has no photons.

**Call:**

```ada
Sound_Horizon (C : Cosmology; Ob0, Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Sound_Horizon (Made.Value, 1.0, 1.0);
```

### Volume_Factor

**In plain words:** Tells you the shape factor that links the volume of a shell to the curvature of space.

**Inputs:**

- the other parameters as in the call below. Redshifts have no unit.

**Result:** A number with no unit.

**It fails when:** The value is at or beyond the antipode of a closed model, so no finite value exists.

**Call:**

```ada
Volume_Factor (V : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Volume_Factor (2.0);
```

### Comoving_Volume

**In plain words:** Tells you how much space lies inside a shell around us, up to a redshift, over the whole sky. Use it to count how many galaxies a survey can hold.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `Z`: the redshift, no unit. Finite and at least 0.

**Result:** The comoving volume in Mpc^3.

**It fails when:** `Z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `Z`, or the result does not fit in the number type.

**Call:**

```ada
Comoving_Volume (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Comoving_Volume (Made.Value, 1.0);
```

### Comoving_Volume_Between

**In plain words:** Tells you how much space lies between two redshifts, over the whole sky.

**Inputs:**

- `C`: the model, made with `Create`.

- the other parameters as in the call below. Redshifts have no unit.

**Result:** The comoving volume in Mpc^3.

**It fails when:** `Z1` or `Z2` is not finite or is below 0, or `Z2` is below `Z1`, or an integral has no finite value.

**Call:**

```ada
Comoving_Volume_Between (C : Cosmology; Z1, Z2 : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Comoving_Volume_Between (Made.Value, 1.0, 2.0);
```

### Differential_Comoving_Volume

**In plain words:** Tells you how much space lies in a thin slice of redshift, in one patch of sky. Use it to predict how many objects a survey sees at each redshift.

**Inputs:**

- `C`: the universe model, made with `Create`.
- `Z`: the redshift, no unit. Finite and at least 0.

**Result:** The volume in Mpc^3 for each unit of redshift and each steradian (a steradian is a unit of sky area).

**It fails when:** `Z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `Z`, or the result does not fit in the number type.

**Call:**

```ada
Differential_Comoving_Volume (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Differential_Comoving_Volume (Made.Value, 1.0);
```

### Virial_Overdensity_Bn98

**In plain words:** Tells you how many times the critical density the mean density inside a just-collapsed halo is, at a redshift. Use it to pick the halo edge.

**Inputs:**

- `c`: Cosmology<T>; flat model with DarkEnergy::Lambda.
- `z`: redshift, finite, at least 0.

**Result:** The overdensity relative to the critical density at z (no unit). About 18 pi^2 for a flat matter-only model.

**It fails when:** z is invalid, or the model is not flat with a cosmological constant (Error::NoValue).

**Call:**

```ada
H.Virial_Overdensity_Bn98 (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := H.Virial_Overdensity_Bn98 (Made.Value, 0.5);
```

**Method:** The Bryan and Norman (1998) fit 18 pi^2 + 82 x - 39 x^2, with x = omega_matter(c, z) - 1.

### Halo_Radius_Kpc

**In plain words:** Tells you the radius of a halo of a given mass, in kpc. Use it to size a halo from its mass.

**Inputs:**

- `c`: model.
- `z`: redshift.
- `mass_msun`: mass in solar masses, above 0.
- `overdensity`: relative to the critical density at z, above 0.

**Result:** The proper radius in kpc.

**It fails when:** an input is invalid, or the result is not finite.

**Call:**

```ada
H.Halo_Radius_Kpc (C : Cosmology; Z, Mass_Msun, Overdensity : Real) return Result
```

**Example:**

```ada
R : constant Result := H.Halo_Radius_Kpc (Made.Value, 0.0, 1.0e12, 200.0);
```

**Method:** The mean density inside R is overdensity times the critical density, so R^3 = 2 G M / (overdensity H(z)^2).

### Halo_Mass_Msun

**In plain words:** Tells you the mass of a halo of a given radius, in solar masses. Use it to weigh a halo from its size.

**Inputs:**

- `c`: model.
- `z`: redshift.
- `radius_kpc`: proper radius in kpc, above 0.
- `overdensity`: relative to the critical density at z, above 0.

**Result:** The mass in solar masses.

**It fails when:** an input is invalid, or the result is not finite.

**Call:**

```ada
H.Halo_Mass_Msun (C : Cosmology; Z, Radius_Kpc, Overdensity : Real) return Result
```

**Example:**

```ada
R : constant Result := H.Halo_Mass_Msun (Made.Value, 0.0, 200.0, 200.0);
```

**Method:** The inverse of halo_radius_kpc: M = overdensity H(z)^2 R^3 / (2 G).

### Nfw_Density_Msun_Kpc3

**In plain words:** Tells you how dense a dark matter halo is at a distance from its centre. Use it for the radial density of an NFW halo.

**Inputs:**

- `mass_msun`: mass inside radius_kpc, above 0.
- `radius_kpc`: halo radius, above 0.
- `concentration`: R / r_s, above 0.
- `r_kpc`: distance from the centre, above 0.

**Result:** The density in solar masses per kpc^3.

**It fails when:** an input is invalid, or r_kpc is 0.

**Call:**

```ada
H.Nfw_Density_Msun_Kpc3 (Mass_Msun, Radius_Kpc, Concentration, R_Kpc : Real) return Result
```

**Example:**

```ada
R : constant Result := H.Nfw_Density_Msun_Kpc3 (1.0e12, 200.0, 8.0, 50.0);
```

**Method:** The Navarro, Frenk and White (1997) profile: M / (4 pi r_s^3 m(C)) / (y (1+y)^2), with m(x) = ln(1+x) - x/(1+x) and y = r / r_s.

### Nfw_Enclosed_Mass_Msun

**In plain words:** Tells you how much mass of an NFW halo lies inside a distance from its centre.

**Inputs:**

- `mass_msun, radius_kpc, concentration`: as for nfw_density_msun_kpc3, all above 0.
- `r_kpc`: distance, at least 0.

**Result:** The enclosed mass in solar masses; 0 at r_kpc = 0.

**It fails when:** an input is invalid.

**Call:**

```ada
H.Nfw_Enclosed_Mass_Msun (Mass_Msun, Radius_Kpc, Concentration, R_Kpc : Real) return Result
```

**Example:**

```ada
R : constant Result := H.Nfw_Enclosed_Mass_Msun (1.0e12, 200.0, 8.0, 50.0);
```

**Method:** M m(y) / m(C), with m(x) = ln(1+x) - x/(1+x); a series is used for small x.

### Nfw_Circular_Velocity_Km_S

**In plain words:** Tells you how fast a body orbits in an NFW halo at a distance from its centre, in km/s.

**Inputs:**

- `mass_msun, radius_kpc, concentration`: above 0.
- `r_kpc`: distance, at least 0.

**Result:** The circular speed in km/s; 0 at r_kpc = 0.

**It fails when:** an input is invalid.

**Call:**

```ada
H.Nfw_Circular_Velocity_Km_S (Mass_Msun, Radius_Kpc, Concentration, R_Kpc : Real) return Result
```

**Example:**

```ada
R : constant Result := H.Nfw_Circular_Velocity_Km_S (1.0e12, 200.0, 8.0, 50.0);
```

**Method:** sqrt(G M(<r) / r) with the enclosed mass of nfw_enclosed_mass_msun.

### Nfw_Potential_Km2_S2

**In plain words:** Tells you the gravity potential of an NFW halo at a distance from its centre, in km^2/s^2.

**Inputs:**

- `mass_msun, radius_kpc, concentration`: above 0.
- `r_kpc`: distance, at least 0.

**Result:** The potential in km^2/s^2, negative; at r_kpc = 0 the limit -G M / (r_s m(C)).

**It fails when:** an input is invalid.

**Call:**

```ada
H.Nfw_Potential_Km2_S2 (Mass_Msun, Radius_Kpc, Concentration, R_Kpc : Real) return Result
```

**Example:**

```ada
R : constant Result := H.Nfw_Potential_Km2_S2 (1.0e12, 200.0, 8.0, 50.0);
```

**Method:** -(G M / (r_s m(C))) ln(1+y) / y, with y = r / r_s.

### Nfw_Convert_Concentration

**In plain words:** Tells you the concentration of a halo when you measure its edge at a different overdensity.

**Inputs:**

- `concentration`: above 0. overdensity_from, overdensity_to: both relative to the same density, above 0.

**Result:** The new concentration C2 (no unit). The new radius is R C2 / C, and the new mass is nfw_enclosed_mass_msun at that radius.

**It fails when:** an input is invalid, or no solution is found within the step limit.

**Call:**

```ada
H.Nfw_Convert_Concentration (Concentration, Overdensity_From, Overdensity_To : Real) return Result
```

**Example:**

```ada
R : constant Result := H.Nfw_Convert_Concentration (8.0, 200.0, 500.0);
```

**Method:** Solves (m(C2)/C2^3) / overdensity_to = (m(C)/C^3) / overdensity_from by bracketing and bisection; m(x)/x^3 falls for all x, so there is one solution.

### Halo_Concentration

**In plain words:** Tells you the typical concentration of a halo of a given mass and redshift, from a named published relation.

**Inputs:**

- `relation`: a ConcentrationRelation, for example from concentration_relation("duttonmaccio2014_nfw_200c").
- `mass_msun_per_h`: mass in solar masses per h, above 0.
- `z`: at least 0.

**Result:** The median NFW concentration (no unit). Outside the redshift range of the set it gives the value of the equation.

**It fails when:** an input is invalid, or the result is not finite.

**Call:**

```ada
H.Halo_Concentration (Relation : Concentration_Relation; Mass_Msun_Per_H : Real; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := H.Halo_Concentration (H.Duffy2008_200c_Full_Z0_2, 1.0e12, 0.0);
```

**Method:** The power law c = A (M/M_pivot)^B (1+z)^D or the log-linear form log10 c = a(z) + b(z) log10(M/M_pivot) of the set.

### Halo_Multiplicity

**In plain words:** Tells you the share of mass in halos of a given size, from a named published mass function fit.

**Inputs:**

- `set`: a MultiplicitySet, for example from multiplicity_set("tinker2008_table2_delta200").
- `sigma`: linear rms density fluctuation, above 0.
- `z`: at least 0.

**Result:** The multiplicity f(sigma) (no unit).

**It fails when:** an input is invalid, or the result is not finite.

**Call:**

```ada
H.Halo_Multiplicity (Set : Multiplicity_Set; Sigma, Z : Real) return Result
```

**Example:**

```ada
R : constant Result := H.Halo_Multiplicity (H.Tinker2008_Table2_Delta200, 1.0, 0.0);
```

**Method:** f(sigma) = A(z) ((sigma/b(z))^(-a(z)) + 1) exp(-c(z)/sigma^2), each coefficient scaled by its power of (1+z).

### Proper_Kpc_Per_Arcsec

**In plain words:** The length across the line of sight, in proper kpc, that one arcsecond covers at redshift `z`: `proper_kpc_per_arcmin` divided by 60.

**Inputs:**

- ``c`, `z` (at least 0). **Fails when:** as `proper_kpc_per_arcmin`.

**Result:** The value in the unit named above.

**It fails when:** an input is outside its stated range, or the result has no finite value.

**Call:**

```ada
P.Proper_Kpc_Per_Arcsec (C : Cosmology; Z : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Proper_Kpc_Per_Arcsec (Made.Value, 1.0);
```

**Method:** Proper kpc per arcminute divided by 60.

### Lookback_Time_Between

**In plain words:** The time in Gyr from redshift `z2` to redshift `z1`, as one integral of dz / ((1+z) H(z)).

**Inputs:**

- ``c`, `z1`, `z2` (both at least 0, `z2` at least `z1`). **Fails when:** an input is invalid or `z2 < z1`.

**Result:** The value in the unit named above.

**It fails when:** an input is outside its stated range, or the result has no finite value.

**Call:**

```ada
P.Lookback_Time_Between (C : Cosmology; Z1, Z2 : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Lookback_Time_Between (Made.Value, 0.5, 1.0);
```

**Method:** One integral of dz / ((1+z) H(z)) from z1 to z2.

### Survey_Comoving_Volume

**In plain words:** The comoving volume in Mpc^3 of a survey between `z1` and `z2` that covers `area_deg2` square degrees: `comoving_volume_between` times area over the whole sky (4 pi (180/pi)^2 square degrees).

**Inputs:**

- ``c`, `z1`, `z2`, `area_deg2` (above 0, at most the whole sky). **Fails when:** an input is out of range.

**Result:** The value in the unit named above.

**It fails when:** an input is outside its stated range, or the result has no finite value.

**Call:**

```ada
P.Survey_Comoving_Volume (C : Cosmology; Z1, Z2, Area_Deg2 : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Survey_Comoving_Volume (Made.Value, 0.5, 1.0, 100.0);
```

**Method:** Shell volume times area over the whole sky area.

### Luminosity_Erg_S

**In plain words:** The luminosity in erg/s from a flux in erg/s/cm^2: 4 pi D_L^2 F. For nu F_nu or lambda F_lambda it gives nu L_nu or lambda L_lambda at the rest frequency or wavelength. `f64` only.

**Inputs:**

- ``c`, `z`, `flux_erg_s_cm2` (at least 0). **Fails when:** the flux is below 0 or not finite, or `z` is invalid.

**Result:** The value in the unit named above.

**It fails when:** an input is outside its stated range, or the result has no finite value.

**Call:**

```ada
P.Luminosity_Erg_S (C : Cosmology; Z, Flux_Erg_S_Cm2 : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Luminosity_Erg_S (Made.Value, 1.0, 1.0e-13);
```

**Method:** 4 pi D_L^2 F with D_L from `luminosity_distance` in cm.

### Flux_Erg_S_Cm2

**In plain words:** The inverse of `luminosity_erg_s`. `f64` only.

**Inputs:**

- ``c`, the model, and the arguments named in plain words above.

**Result:** The value in the unit named above.

**It fails when:** an input is outside its stated range, or the result has no finite value.

**Call:**

```ada
P.Flux_Erg_S_Cm2 (C : Cosmology; Z, Luminosity_Erg_S : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Flux_Erg_S_Cm2 (Made.Value, 1.0, 1.0e44);
```

**Method:** L over 4 pi D_L^2 with D_L in cm.

### Band_Luminosity_Erg_S

**In plain words:** The luminosity in a rest-frame energy band from the flux in the same observed band, for a photon spectrum proportional to E^(-Gamma): 4 pi D_L^2 F (1+z)^(Gamma - 2). `photon_index` has no default. `f64` only.

**Inputs:**

- ``c`, the model, and the arguments named in plain words above.

**Result:** The value in the unit named above.

**It fails when:** an input is outside its stated range, or the result has no finite value.

**Call:**

```ada
P.Band_Luminosity_Erg_S (C : Cosmology; Z, Flux_Erg_S_Cm2, Photon_Index : Real) return Result
```

**Example:**

```ada
R : constant Result := P.Band_Luminosity_Erg_S (Made.Value, 1.0, 1.0e-13, 1.7);
```

**Method:** 4 pi D_L^2 F (1+z)^(Gamma - 2).

### Settings and config text

The generic package `Ricemath_Cosmo.Settings` (instance of `Model`, `Parameter_Sets`, `Halo`, `Density`, `Distance` and `Time`) holds the settings record `Cosmo_Settings` and reads config text. It has the same keys, errors (line and byte range from 0), written text and fingerprint as the Rust crate. Nothing is read when the program starts: your program calls `Settings_From_File` or `Settings_From_Env` itself.

- `Default_Settings`: Planck 2018, radiation on, a cosmological constant, overdensity 200 times critical.
- `Get`, `Set`, `Set_Fraction`, `Set_Named`, `Validate`: one key at a time. `Err.Kind = None` means no error.
- `Apply_Yaml`, `Apply_Env_Text`, `Apply_Env_Var`, `From_Yaml`, `From_Env_Text`: config text in the `.yml` section `cosmo:` or in `RICEMATH_COSMO_*` lines. On an error the settings stay as they were.
- `Settings_From_File (Name, S, Status, Err)`: reads a `.yml` file by its name. `Status` is `File_Read`, `File_Unreadable` or `File_Bad_Config`.
- `Yaml` and `Fingerprint`: the full settings as text, and its FNV-1a 64-bit hash. The fingerprint of `Default_Settings` is 16982217922858535653, the same as in Rust, Go and JavaScript.
- `Comoving_Distance_With`, `Luminosity_Distance_With`, `Angular_Diameter_Distance_With`, `Lookback_Time_With`, `Age_With`, `Proper_Kpc_Per_Arcsec_With`, `Luminosity_Erg_S_With`, `Halo_Radius_Kpc_With`, `Halo_Mass_Msun_With`, `Halo_Concentration_With`, `Halo_Multiplicity_With`: the call with the model of the settings. The bits are the same as the plain call.

### Named parameter sets

`Parameter_Sets.Cosmology_Set_By_Key (Key, Set)` fills a record `Cosmology_Set` with the values of a published set. The keys are `Set_Key (1)` to `Set_Key (Set_Count)`. `Cosmology_From_Set (Set)` returns the flat model of the set, and `Ob0 (Set)` returns the baryon fraction. A key that names no set gives the error kind `Invalid_Input` for `key`. The sets are tested in `ada/tests/sets_tests.adb`.

`Halo.Concentration_Relation_By_Key` and `Halo.Multiplicity_Set_By_Key` do the same for the named halo relations; `Found` is `False` for an unknown key.

### Example with output

The program `ada/examples/halo_example.adb` uses a named set, a halo radius, a circular speed, a scale and one invalid input. The gate builds it and compares its output with the block below.

```text
radius in kpc: 2.11634099173028E+02
speed at the radius in km/s: 1.42556729202952E+02
scale in kpc per arcsec: 8.24835947370008E+00
radius of a halo of mass -1: error: invalid input mass_msun: must be greater than 0
```

## Errors

There are three error kinds. `Err.Kind` holds the kind.

| Kind | Text | Meaning |
| --- | --- | --- |
| `Invalid_Input` | `invalid input <name>: <reason>` | An input is not a number, or is outside its range. |
| `No_Value` | `no value: <reason>` | The inputs are valid, but the result has no finite value there. |
| `No_Convergence` | `no convergence: <reason>` | A repeated calculation did not finish within its limit. |

`Ricemath_Cosmo.Message (Err)` gives the text. The text is the same as the Rust text.

## Number types

Each unit is generic over a float type. Use `Long_Float` for the best accuracy. Use `Float` for less memory. The model and all inputs must have the same type. A result can differ from the Rust result in the last bits, because the maths functions come from the Ada run time.

## Release notes

The version is the version of the Rust crate. The constant `Ricemath_Cosmo.Version` holds it.

- 0.1.1: the Ada crate `ricemath_cosmo` has the same 31 functions as the Rust crate, for `Float` and `Long_Float`.
- 0.1.1: the crate has no dependency.

For all changes of the library, read the [full change log](https://github.com/ricemath/ricemath-cosmo/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cosmo/issues).

## Technical notes

- The Ada steps of `tools/gate.sh` build the library with warnings as errors, run the AUnit tests, and check the style.
- The AUnit test `ada/tests/doc_tests.adb` runs the example, compares its code and output with this page, and checks that each public function has a section here.

Not in this language: omega_matter_u, omega_matter_propagate, omega_dark_energy_u, omega_dark_energy_propagate, omega_photon_u, omega_photon_propagate, omega_neutrino_u, omega_neutrino_propagate, omega_curvature_u, omega_curvature_propagate, critical_density_u, critical_density_propagate, dark_energy_density_scale_u, dark_energy_density_scale_propagate, dark_energy_w_u, dark_energy_w_propagate, growth_factor_u, growth_factor_propagate, growth_rate_u, growth_rate_propagate, comoving_distance_u, comoving_distance_propagate, luminosity_distance_u, luminosity_distance_propagate, angular_diameter_distance_u, angular_diameter_distance_propagate, e_function_u, e_function_propagate, inv_e_function_u, inv_e_function_propagate, hubble_parameter_u, hubble_parameter_propagate, redshift_at_comoving_distance_u, redshift_at_comoving_distance_propagate, redshift_at_luminosity_distance_u, redshift_at_luminosity_distance_propagate, redshift_at_distance_modulus_u, redshift_at_distance_modulus_propagate, proper_kpc_per_arcmin_u, proper_kpc_per_arcmin_propagate, comoving_kpc_per_arcmin_u, comoving_kpc_per_arcmin_propagate, lookback_time_u, lookback_time_propagate, age_u, age_propagate, redshift_at_lookback_time_u, redshift_at_lookback_time_propagate, redshift_at_age_u, redshift_at_age_propagate, distance_modulus_u, distance_modulus_propagate, transfer_eh98_u, transfer_eh98_propagate, transfer_eh98_nowiggle_u, transfer_eh98_nowiggle_propagate, transverse_comoving_distance_u, transverse_comoving_distance_propagate, particle_horizon_u, particle_horizon_propagate, comoving_volume_u, comoving_volume_propagate, differential_comoving_volume_u, differential_comoving_volume_propagate, angular_diameter_distance_between_propagate, angular_diameter_distance_between_u, comoving_distance_between_propagate, comoving_distance_between_u, comoving_volume_between_propagate, comoving_volume_between_u., power_spectrum_eh98_u, power_spectrum_eh98_propagate, sigma8_from_amplitude_u, sigma8_from_amplitude_propagate, amplitude_from_sigma8_u, amplitude_from_sigma8_propagate, sound_horizon_u, sound_horizon_propagate

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cosmo/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

