# ricemath-cosmo, for Ada

**Languages:** [Rust](https://github.com/ricemath/ricemath-cosmo/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cosmo/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cosmo/blob/main/python/README.md <<cut 1485 chars by kit>>

`ricemath-cosmo` is a library that does the maths of the expanding universe. You give it a model of the universe and the redshift of a far object. It tells you how far away the object is, how old its light is and how big it looks.

This page is for the Ada package `Ricemath_Cosmo`. It is a native Ada 2022 port of the Rust library. It has the same 31 functions, and a few more that the Rust modules have.

Words used on this page:

- **Redshift (`Z`)**: a number that tells how much the light of an object is stretched. A larger redshift means a farther and older object.
- **Mpc**: a megaparsec, a length of about 3.26 million light-years.
- **Gyr**: a gigayear, one billion years.
- **Hubble constant (`H0`)**: the expansion rate of the universe today, in km/s for each Mpc of distance.
- **Matter share (`Om0`)**: the part of the total density of the universe that is matter.

## Install

Add the library to your Alire crate:

```text
alr with ricemath_cosmo
```

Or use a clone of the repository. Put this line in your project file, with the right path:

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

Every function takes the model `C` and returns a `Result`. A `Result` has a Boolean `Ok`. When `Ok` is true, read `Value`. When `Ok` is false, read `Err`, and use `Ricemath_Cosmo.Message (Err)` for its text. Functions do not raise exception <<cut 16 chars by kit>>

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

**It fails when:** `Z` is not finite or is below 0. Or `E(z)` squared is not above 0 at this `Z`, or the result does n
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 20891 bytes)
