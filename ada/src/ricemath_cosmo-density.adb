package body Ricemath_Cosmo.Density
  with SPARK_Mode => Off --  Floating point density formulas.
is
   use M.Ops;
   function Scaled
     (C : Cosmology; Z : Real; A, P : out Real; Growth : Boolean := False)
      return Error
   is
      E : Error;
   begin
      A := 0.0;
      P := 0.0;
      if Growth
        and then (De (C).Kind /= Lambda
                  or else Ogamma0 (C) + Onu0 (C) /= 0.0
                  or else Om0 (C) <= 0.0)
      then
         return
           Invalid_Input_Error
             ("c", "growth requires Lambda, no radiation and positive matter");
      end if;
      E := Check ("z", Z);
      if E.Kind /= Ok then
         return E;
      end if;
      A := 1.0 / (1.0 + Z);
      P := Scaled_E2 (C, A);
      if P > 0.0 then
         return (Kind => Ok);
      end if;
      return No_Value_Error ("P(a) is not greater than 0 at this redshift");
   end Scaled;
   function Omega_Matter (C : Cosmology; Z : Real) return Result is
      A, P : Real;
      E    : constant Error := Scaled (C, Z, A, P);
   begin
      if E.Kind /= Ok then
         return (False, E);
      end if;
      return Value (Om0 (C) * A / P);
   end Omega_Matter;
   function Omega_Dark_Energy (C : Cosmology; Z : Real) return Result is
      A, P : Real;
      E    : constant Error := Scaled (C, Z, A, P);
   begin
      if E.Kind /= Ok then
         return (False, E);
      end if;
      return
        Value
          ((if Ode0 (C) = 0.0
            then 0.0
            else Ode0 (C) * Dark_Energy_Term (C, A) / P));
   end Omega_Dark_Energy;
   function Omega_Photon (C : Cosmology; Z : Real) return Result is
      A, P : Real;
      E    : constant Error := Scaled (C, Z, A, P);
   begin
      if E.Kind /= Ok then
         return (False, E);
      end if;
      return Value (Ogamma0 (C) / P);
   end Omega_Photon;
   function Omega_Neutrino (C : Cosmology; Z : Real) return Result is
      A, P : Real;
      E    : constant Error := Scaled (C, Z, A, P);
   begin
      if E.Kind /= Ok then
         return (False, E);
      end if;
      return Value (Onu0 (C) / P);
   end Omega_Neutrino;
   function Omega_Curvature (C : Cosmology; Z : Real) return Result is
      A, P : Real;
      E    : constant Error := Scaled (C, Z, A, P);
   begin
      if E.Kind /= Ok then
         return (False, E);
      end if;
      return Value (Ok0 (C) * A * A / P);
   end Omega_Curvature;
   function Critical_Density (C : Cosmology; Z : Real) return Result is
      A, P, E, H : Real;
      Err        : constant Error := Scaled (C, Z, A, P);
   begin
      if Err.Kind /= Ok then
         return (False, Err);
      end if;
      E := (1.0 + Z) * (1.0 + Z) * Sqrt (P);
      H := H0 (C) * E;
      return
        Value
          ((Real (Constants_64.Critical_Density_Kg_M3_Per_H2) * H0 (C) * E)
           * H);
   end Critical_Density;
   function Dark_Energy_Density_Scale (C : Cosmology; Z : Real) return Result
   is
      E : constant Error := Check ("z", Z);
      Y : constant Real := 1.0 + Z;
      D : constant Dark_Energy := De (C);
   begin
      if E.Kind /= Ok then
         return (False, E);
      end if;
      case D.Kind is
         when Lambda     =>
            return Value (1.0);

         when Constant_W =>
            return Value (Powf (Y, 3.0 * (1.0 + D.W)));

         when W0_Wa      =>
            return
              Value
                (Powf (Y, 3.0 * (1.0 + D.W0 + D.Wa))
                 * Exp (-3.0 * D.Wa * (Z / Y)));
      end case;
   end Dark_Energy_Density_Scale;
   function Dark_Energy_W (C : Cosmology; Z : Real) return Result is
      E : constant Error := Check ("z", Z);
      D : constant Dark_Energy := De (C);
   begin
      if E.Kind /= Ok then
         return (False, E);
      end if;
      case D.Kind is
         when Lambda     =>
            return (True, -1.0);

         when Constant_W =>
            return (True, D.W);

         when W0_Wa      =>
            return (True, D.W0 + D.Wa * (Z / (1.0 + Z)));
      end case;
   end Dark_Energy_W;
   function Growth_Integral (C : Cosmology; A : Real) return Result is
      function F (S : Real) return Real is
         S2 : constant Real := S * S;
         P  : constant Real := Scaled_E2 (C, S2);
      begin
         return
           (if P > 0.0
            then 2.0 * S2 * S2 * S2 * S / (P * Sqrt (P))
            else Sqrt (-1.0));
      end F;
   begin
      return Integrate (F'Access, 0.0, Sqrt (A));
   end Growth_Integral;
   function Growth_Factor (C : Cosmology; Z : Real) return Result is
      A, P  : Real;
      E     : constant Error := Scaled (C, Z, A, P, True);
      I0, I : Result;
   begin
      if E.Kind /= Ok then
         return (False, E);
      end if;
      I0 := Growth_Integral (C, 1.0);
      if not I0.Ok then
         return I0;
      end if;
      if Z = 0.0 then
         return Value (1.0);
      end if;
      I := Growth_Integral (C, A);
      if not I.Ok then
         return I;
      end if;
      return
        Value
          ((Sqrt (P) * I.Value / (A * A))
           / (Sqrt (Scaled_E2 (C, 1.0)) * I0.Value));
   end Growth_Factor;
   function Growth_Rate (C : Cosmology; Z : Real) return Result is
      A, P, A2, Dp : Real;
      E            : constant Error := Scaled (C, Z, A, P, True);
      I            : Result;
   begin
      if E.Kind /= Ok then
         return (False, E);
      end if;
      I := Growth_Integral (C, A);
      if not I.Ok then
         return I;
      end if;
      A2 := A * A;
      Dp := Om0 (C) + 2.0 * Ok0 (C) * A + 4.0 * Ode0 (C) * A2 * A;
      return
        Value (A * Dp / (2.0 * P) - 2.0 + A2 * A2 / (P * Sqrt (P) * I.Value));
   end Growth_Rate;
end Ricemath_Cosmo.Density;
