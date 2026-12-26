with Ada.Numerics;
with Ricemath_Cosmo.Distance;

package body Ricemath_Cosmo.Transverse
  with SPARK_Mode => Off --  Floating point distance integrals.
is
   package D is new Ricemath_Cosmo.Distance (M);
   use M.Ops;
   function Hubble_Distance (C : Cosmology) return Real
   is (Real (Constants_64.Speed_Of_Light_Km_S) / H0 (C));
   function Transverse_Comoving_Distance
     (C : Cosmology; Z : Real) return Result
   is (D.Transverse_Comoving_Distance (C, Z));
   function Chi_Between (C : Cosmology; Z1, Z2 : Real) return Result is
      function F (X : Real) return Real is
         A : constant Real := Exp (-X);
         P : constant Real := Scaled_E2 (C, A);
      begin
         return (if P > 0.0 then A / Sqrt (P) else Sqrt (-1.0));
      end F;
      E1 : constant Error := Check ("z1", Z1);
      E2 : constant Error := Check ("z2", Z2);
   begin
      if E1.Kind /= Ok then
         return (False, E1);
      elsif E2.Kind /= Ok then
         return (False, E2);
      elsif Z2 < Z1 then
         return (False, Invalid_Input_Error ("z2", "must be at least z1"));
      end if;
      return Integrate (F'Access, Ln_1P (Z1), Ln_1P (Z2));
   end Chi_Between;
   function Comoving_Distance_Between
     (C : Cosmology; Z1, Z2 : Real) return Result
   is
      X : constant Result := Chi_Between (C, Z1, Z2);
   begin
      return (if X.Ok then Value (Hubble_Distance (C) * X.Value) else X);
   end Comoving_Distance_Between;
   function Angular_Diameter_Distance_Between
     (C : Cosmology; Z1, Z2 : Real) return Result
   is
      X       : constant Result := Chi_Between (C, Z1, Z2);
      U, T, S : Real;
   begin
      if not X.Ok then
         return X;
      end if;
      U := Ok0 (C) * X.Value * X.Value;
      S := 1.0;
      if U > 0.0 then
         T := Sqrt (U);
         S := Sinh (T) / T;
      elsif U < 0.0 then
         T := Sqrt (-U);
         if T >= Real (Long_Float'(Ada.Numerics.Pi)) then
            return
              (False,
               No_Value_Error
                 ("the point is at or beyond the antipode"
                  & " of the closed model"));
         end if;
         S := Sin (T) / T;
      end if;
      return Value (Hubble_Distance (C) * X.Value * S / (1.0 + Z2));
   end Angular_Diameter_Distance_Between;
   function Horizon
     (C : Cosmology; Z, Ob0 : Real; Sound : Boolean) return Result
   is
      R0    : constant Real :=
        (if Sound then 3.0 * Ob0 / (4.0 * Ogamma0 (C)) else 0.0);
      function F (S : Real) return Real is
         A : constant Real := S * S;
         P : constant Real := Scaled_E2 (C, A);
      begin
         if P <= 0.0 then
            return Sqrt (-1.0);
         elsif Sound then
            return 2.0 * S / (Sqrt (P) * Sqrt (3.0 * (1.0 + R0 * A)));
         end if;
         return 2.0 * S / Sqrt (P);
      end F;
      W     : constant Real :=
        (case De (C).Kind is
           when Lambda     => -1.0,
           when Constant_W => De (C).W,
           when W0_Wa      => De (C).W0 + De (C).Wa);
      Upper : constant Real := 1.0 / Sqrt (1.0 + Z);
      --  Dark energy only: the integrand is S ** (3 w) at 0.
      Tail  : constant Boolean :=
        not Sound
        and then Om0 (C) = 0.0
        and then Ogamma0 (C) + Onu0 (C) = 0.0
        and then Ok0 (C) = 0.0
        and then Ode0 (C) /= 0.0
        and then 3.0 * W > -1.0
        and then 3.0 * W < 0.0;
      I     : constant Result :=
        (if Tail
         then Integrate_Power_Tail (F'Access, Upper, 3.0 * W)
         else Integrate (F'Access, 0.0, Upper));
   begin
      return (if I.Ok then Value (Hubble_Distance (C) * I.Value) else I);
   end Horizon;
   function Particle_Horizon (C : Cosmology; Z : Real) return Result is
      E : constant Error := Check ("z", Z);
      W : constant Real :=
        (case De (C).Kind is
           when Lambda     => -1.0,
           when Constant_W => De (C).W,
           when W0_Wa      => De (C).W0 + De (C).Wa);
   begin
      if E.Kind /= Ok then
         return (False, E);
      elsif Ogamma0 (C) + Onu0 (C) = 0.0
        and then Om0 (C) = 0.0
        and then (Ode0 (C) = 0.0 or else 1.0 - 3.0 * W >= 2.0)
      then
         return
           (False,
            No_Value_Error
              ("the particle horizon integral has no finite value"));
      end if;
      return Horizon (C, Z, 0.0, False);
   end Particle_Horizon;
   function Sound_Horizon (C : Cosmology; Ob0, Z : Real) return Result is
      E1 : constant Error := Check ("ob0", Ob0);
      E2 : constant Error := Check ("z", Z);
   begin
      if E1.Kind /= Ok then
         return (False, E1);
      elsif Ob0 > Om0 (C) then
         return (False, Invalid_Input_Error ("ob0", "must not exceed om0"));
      elsif E2.Kind /= Ok then
         return (False, E2);
      elsif Ogamma0 (C) = 0.0 then
         return (False, No_Value_Error ("the sound horizon requires photons"));
      end if;
      return Horizon (C, Z, Ob0, True);
   end Sound_Horizon;
end Ricemath_Cosmo.Transverse;
