package body Ricemath_Cosmo.Time
  with SPARK_Mode => Off --  Floating point time integrals.
is
   use M.Ops;
   function Hubble_Time (C : Cosmology) return Real
   is (Real (Constants_64.Hubble_Time_Gyr_Km_S_Mpc) / H0 (C));
   function Compute (C : Cosmology; Z : Real; Is_Age : Boolean) return Result
   is
      E        : constant Error := Check ("z", Z);
      Dark     : constant Dark_Energy := De (C);
      Early_W  : Real := -1.0;
      Integral : Result;
      Upper    : Real;
      function F (X : Real) return Real is
         A : constant Real := (if Is_Age then X * X else Exp (-X));
         P : constant Real := Scaled_E2 (C, A);
      begin
         if P > 0.0 then
            return
              (if Is_Age then 2.0 * X * A / Sqrt (P) else A * A / Sqrt (P));
         end if;
         return Sqrt (-1.0);
      end F;
   begin
      if E.Kind /= Ok then
         return (False, E);
      end if;
      if Is_Age then
         case Dark.Kind is
            when Lambda     =>
               null;

            when Constant_W =>
               Early_W := Dark.W;

            when W0_Wa      =>
               Early_W := Dark.W0 + Dark.Wa;
         end case;
         if Ogamma0 (C) + Onu0 (C) = 0.0
           and then Om0 (C) = 0.0
           and then Ok0 (C) <= 0.0
           and then (Ode0 (C) = 0.0 or else Early_W <= -1.0)
         then
            return
              (False, No_Value_Error ("the age integral has no finite value"));
         end if;
      end if;
      Upper := (if Is_Age then 1.0 / Sqrt (1.0 + Z) else Ln_1P (Z));
      if Is_Age
        and then Om0 (C) = 0.0
        and then Ogamma0 (C) + Onu0 (C) = 0.0
        and then Ok0 (C) = 0.0
        and then Ode0 (C) /= 0.0
        and then 2.0 + 3.0 * Early_W > -1.0
        and then 2.0 + 3.0 * Early_W < 0.0
      then
         --  Dark energy only: the integrand is S ** (2 + 3 w) at 0.
         Integral :=
           Integrate_Power_Tail (F'Access, Upper, 2.0 + 3.0 * Early_W);
      else
         Integral := Integrate (F'Access, 0.0, Upper);
      end if;
      if not Integral.Ok then
         return Integral;
      end if;
      return Value (Hubble_Time (C) * Integral.Value);
   end Compute;
   function Lookback_Time (C : Cosmology; Z : Real) return Result
   is (Compute (C, Z, False));
   function Age (C : Cosmology; Z : Real) return Result
   is (Compute (C, Z, True));
end Ricemath_Cosmo.Time;
