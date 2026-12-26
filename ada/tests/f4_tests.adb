with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Cosmo; use Ricemath_Cosmo;
with Ricemath_Cosmo.Model, Ricemath_Cosmo.Time, Ricemath_Cosmo.Transverse;
with Ricemath_Cosmo.Hubble; with Ada.Numerics.Long_Elementary_Functions; use Ada.Numerics.Long_Elementary_Functions;

--  Finding F4: age and particle horizon of a dark-energy-only model converge (closed forms
--  2 s^(3+3w)/(3+3w) and 2 s^(1+3w)/(1+3w), s = 1/sqrt(1+z)); f32 E does not overflow early.
procedure F4_Tests is
   generic
      type Real is digits <>;
      Tol : Long_Float;
   procedure Run;
   procedure Run is
      package M is new Ricemath_Cosmo.Model (Real);
      package Tm is new Ricemath_Cosmo.Time (M);
      package Tv is new Ricemath_Cosmo.Transverse (M);
      use M; use M.Types; use M.Ops;
      Zs : constant array (1 .. 3) of Real := [0.0, 0.53, 1.0E6];
      Ca : constant Cosmology :=
        Create (70.0, 0.0, 0.0, (Kind => Constant_W, W => -0.9), Radiation_None, True).Value;
      Ch : constant Cosmology :=
        Create (70.0, 0.0, 0.0, (Kind => Constant_W, W => -0.3), Radiation_None, True).Value;
      R : Result;
      S, Want : Long_Float;
   begin
      for Z of Zs loop
         S := 1.0 / Sqrt (To_F64 (Z) + 1.0);
         R := Tm.Age (Ca, Z);
         Want := To_F64 (Tm.Hubble_Time (Ca)) * 2.0 * S ** 0.3 / 0.3;
         Assert (R.Ok, "age converges");
         Assert (abs (To_F64 (R.Value) - Want) <= Tol * Want, "age value");
         R := Tv.Particle_Horizon (Ch, Z);
         Want := To_F64 (Tv.Hubble_Distance (Ch)) * 2.0 * S ** 0.1 / 0.1;
         Assert (R.Ok, "horizon converges");
         Assert (abs (To_F64 (R.Value) - Want) <= Tol * Want, "horizon value");
      end loop;
   end Run;
   procedure Run_F64 is new Run (Long_Float, 1.0E-11);
   procedure Run_F32 is new Run (Float, 1.0E-4);
   package M32 is new Ricemath_Cosmo.Model (Float);
   package H32 is new Ricemath_Cosmo.Hubble (M32);
   Cl : constant M32.Cosmology :=
     M32.Create (67.5, 0.31, 0.0, (Kind => Lambda), (T_Cmb0 => 2.725, N_Eff => 3.046), True).Value;
   E, I : M32.Types.Result;
begin
   Run_F64;
   Run_F32;
   E := H32.E_Function (Cl, 3.1E19);
   I := H32.Inv_E_Function (Cl, 3.1E19);
   Assert (E.Ok and then E.Value > 1.0E36 and then E.Value < 1.0E37, "f32 E at 3.1e19");
   Assert (I.Ok and then I.Value > 1.0E-37 and then I.Value < 1.0E-36, "f32 1/E at 3.1e19");
end F4_Tests;
