with Ricemath_Cosmo.Density;
with Ricemath_Cosmo.Hubble;

package body Ricemath_Cosmo.Halo
  with SPARK_Mode => Off --  Floating point halo formulas and named relations.
is
   package Dn is new Ricemath_Cosmo.Density (M);
   package Hb is new Ricemath_Cosmo.Hubble (M);
   use M.Ops;

   Solar_Mass_Parameter_M3_S2 : constant Long_Float := 1.327_124_4e20;
   Pi_64                      : constant Long_Float := 3.141_592_653_589_793_238_462_643;

   --  The two constants are computed in the order of the Rust code.
   function Radius_Constant return Real
   is (From_F64
         (2.0e3 * Solar_Mass_Parameter_M3_S2 / Constants_64.Megaparsec_M));
   function G_Kpc_Km2_S2_Per_Msun return Real
   is (From_F64
         (Solar_Mass_Parameter_M3_S2 / (Constants_64.Megaparsec_M * 1.0e3)));

   Pi : constant Real := Real (Pi_64);

   function Nfw_M (X : Real) return Real is
   begin
      if X < C (0.1) then
         declare
            Term : Real := X * X;
            Sum  : Real := 0.0;
            Sign : Real := 1.0;
            K    : Long_Float := 2.0;
         begin
            while K < 30.0 loop
               Sum := Sum + Sign * (C ((K - 1.0) / K) * Term);
               Term := Term * X;
               Sign := -Sign;
               K := K + 1.0;
            end loop;
            return Sum;
         end;
      end if;
      return Ln_1P (X) - X / (1.0 + X);
   end Nfw_M;

   function Fail (E : Error) return Result is (False, E);

   function Finite_Result (V : Real) return Result
   is (if Is_Finite (V)
       then (True, V)
       else
         (False,
          No_Value_Error
            ("the result is not finite or is above the largest value of the type")));

   function Check_Halo (Mass, Radius, Conc : Real) return Error is
      E : Error := Check ("mass_msun", Mass, True);
   begin
      if E.Kind /= Ok then
         return E;
      end if;
      E := Check ("radius_kpc", Radius, True);
      if E.Kind /= Ok then
         return E;
      end if;
      return Check ("concentration", Conc, True);
   end Check_Halo;

   function Virial_Overdensity_Bn98 (C : Cosmology; Z : Real) return Result is
   begin
      if Ok0 (C) /= 0.0 or else De (C).Kind /= Lambda then
         return
           (False,
            No_Value_Error
              ("the fit is for a flat model with a cosmological constant"));
      end if;
      declare
         Om : constant Result := Dn.Omega_Matter (C, Z);
      begin
         if not Om.Ok then
            return Om;
         end if;
         declare
            X   : constant Real := Om.Value - 1.0;
            Pi2 : constant Real := Pi * Pi;
         begin
            return
              (True, C_Of (18.0) * Pi2 + C_Of (82.0) * X - C_Of (39.0) * (X * X));
         end;
      end;
   end Virial_Overdensity_Bn98;
end Ricemath_Cosmo.Halo;
