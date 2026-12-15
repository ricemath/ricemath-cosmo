with Ada.Numerics;
with Ricemath_Cosmo.Transverse;

package body Ricemath_Cosmo.Volume
  with SPARK_Mode => Off --  Floating point volume integrals.
is
   package T is new Ricemath_Cosmo.Transverse (M);
   use M.Ops;
   Pi       : constant Real := Real (Long_Float'(Ada.Numerics.Pi));
   Antipode : constant String :=
     "the point is at or beyond the antipode of the closed model";

   function Chi (C : Cosmology; Z : Real) return Result is
      function F (X : Real) return Real is
         A : constant Real := Exp (-X);
         P : constant Real := Scaled_E2 (C, A);
      begin
         return (if P > 0.0 then A / Sqrt (P) else Sqrt (-1.0));
      end F;
   begin
      return Integrate (F'Access, 0.0, Ln_1P (Z));
   end Chi;

   function Volume_Factor (V : Real) return Result is
      Sum  : Real := 1.0;
      Term : Real := 1.0;
      Den  : Real;
      Tt   : Real;
   begin
      if abs V <= 4.0 then
         for N in 0 .. 39 loop
            Den := Real (Long_Float ((2 * N + 4) * (2 * N + 5)));
            Term := Term * V / Den;
            Sum := Sum + Term;
            exit when abs Term <= 0.25 * Real'Model_Epsilon * abs Sum;
         end loop;
         return (True, Sum);
      elsif V > 4.0 then
         Tt := Sqrt (V);
         return (True, 6.0 * (Sinh (Tt) / Tt - 1.0) / V);
      end if;
      Tt := Sqrt (-V);
      if Tt >= 2.0 * Pi then
         return (False, No_Value_Error (Antipode));
      end if;
      return (True, 6.0 * (Sin (Tt) / Tt - 1.0) / V);
   end Volume_Factor;

   function Comoving_Volume (C : Cosmology; Z : Real) return Result is
      E    : constant Error := Check ("z", Z);
      X, G : Result;
      D    : Real;
   begin
      if E.Kind /= Ok then
         return (False, E);
      end if;
      X := Chi (C, Z);
      if not X.Ok then
         return X;
      end if;
      G := Volume_Factor (4.0 * Ok0 (C) * X.Value * X.Value);
      if not G.Ok then
         return G;
      end if;
      D := T.Hubble_Distance (C) * X.Value;
      return Value (4.0 * Pi / 3.0 * D * D * D * G.Value);
   end Comoving_Volume;

   function Shell_Factor (U : Real) return Real is
      Tt : Real;
   begin
      if U > 0.0 then
         Tt := Sqrt (U);
         return Sinh (Tt) / Tt;
      elsif U < 0.0 then
         Tt := Sqrt (-U);
         return Sin (Tt) / Tt;
      end if;
      return 1.0;
   end Shell_Factor;

   function Comoving_Volume_Between
     (C : Cosmology; Z1, Z2 : Real) return Result
   is
      E1           : constant Error := Check ("z1", Z1);
      E2           : constant Error := Check ("z2", Z2);
      function F (X : Real) return Real is
         R : constant Real := X * Shell_Factor (Ok0 (C) * X * X);
      begin
         return R * R;
      end F;
      D_H          : constant Real := T.Hubble_Distance (C);
      X1, B, Shell : Result;
      Dx           : Real;
   begin
      if E1.Kind /= Ok then
         return (False, E1);
      elsif E2.Kind /= Ok then
         return (False, E2);
      elsif Z2 < Z1 then
         return (False, Invalid_Input_Error ("z2", "must be at least z1"));
      end if;
      X1 := Chi (C, Z1);
      if not X1.Ok then
         return X1;
      end if;
      B := T.Comoving_Distance_Between (C, Z1, Z2);
      if not B.Ok then
         return B;
      end if;
      Dx := B.Value / D_H;
      if Ok0 (C) < 0.0 and then Sqrt (-Ok0 (C)) * (X1.Value + Dx) >= Pi then
         return (False, No_Value_Error (Antipode));
      end if;
      Shell := Integrate (F'Access, X1.Value, X1.Value + Dx);
      if not Shell.Ok then
         return Shell;
      end if;
      return Value (4.0 * Pi * D_H * D_H * D_H * Shell.Value);
   end Comoving_Volume_Between;

   function Differential_Comoving_Volume
     (C : Cosmology; Z : Real) return Result
   is
      E              : constant Error := Check ("z", Z);
      Y, P, U, M_Mpc : Real;
      R              : Result;
   begin
      if E.Kind /= Ok then
         return (False, E);
      end if;
      Y := 1.0 + Z;
      P := Scaled_E2 (C, 1.0 / Y);
      if not (P > 0.0) then
         return (False, No_Value_Error ("E(z)^2 is not greater than 0"));
      end if;
      R := Chi (C, Z);
      if not R.Ok then
         return R;
      end if;
      U := Ok0 (C) * R.Value * R.Value;
      if U < 0.0 and then Sqrt (-U) >= Pi then
         return (False, No_Value_Error (Antipode));
      end if;
      M_Mpc := T.Hubble_Distance (C) * (R.Value * Shell_Factor (U));
      return
        Value
          (T.Hubble_Distance (C) * M_Mpc * M_Mpc * (1.0 / (Y * Y * Sqrt (P))));
   end Differential_Comoving_Volume;
end Ricemath_Cosmo.Volume;
