with Ricemath_Cosmo.Density;

package body Ricemath_Cosmo.Uncertain_Density
  with SPARK_Mode => Off --  Floating point density formulas.
is
   package D is new Ricemath_Cosmo.Density (M);

   --  Selector of the plain function that an overload wraps.
   type Kind_Of is
     (Matter,
      Dark,
      Photon,
      Neutrino,
      Curvature,
      Critical,
      Density_Scale);

   --  dP/da for P(a) = (Og+Onu) + Om a + Ok a^2 + Ode Dt(a).
   function Dp (C : Cosmology; A : Real) return Real is
      Dk    : constant Dark_Energy := De (C);
      K, Wa : Real;
   begin
      case Dk.Kind is
         when Lambda     =>
            K := 4.0;
            Wa := 0.0;

         when Constant_W =>
            K := 1.0 - 3.0 * Dk.W;
            Wa := 0.0;

         when W0_Wa      =>
            K := 1.0 - 3.0 * (Dk.W0 + Dk.Wa);
            Wa := Dk.Wa;
      end case;
      return
        Om0 (C)
        + 2.0 * Ok0 (C) * A
        + (if Ode0 (C) = 0.0
           then 0.0
           else Ode0 (C) * Dark_Energy_Term (C, A) * (K / A + 3.0 * Wa));
   end Dp;

   --  Derivative with respect to z; the plain call already accepted Z.
   function Dz
     (C : Cosmology; Z : Real; K : Kind_Of; Plain_Value : Real) return Real
   is
      A  : constant Real := 1.0 / (1.0 + Z);
      P  : constant Real := Scaled_E2 (C, A);
      P1 : constant Real := Dp (C, A);
      Dk : constant Dark_Energy := De (C);
      Da : Real;
   begin
      case K is
         when Matter        =>
            Da := Om0 (C) * (P - A * P1) / (P * P);

         when Dark          =>
            if Ode0 (C) = 0.0 then
               Da := 0.0;
            else
               declare
                  Dt  : constant Real := Dark_Energy_Term (C, A);
                  Dt1 : constant Real :=
                    (P1 - Om0 (C) - 2.0 * Ok0 (C) * A) / Ode0 (C);
               begin
                  Da := Ode0 (C) * (Dt1 * P - Dt * P1) / (P * P);
               end;
            end if;

         when Photon        =>
            Da := -Ogamma0 (C) * P1 / (P * P);

         when Neutrino      =>
            Da := -Onu0 (C) * P1 / (P * P);

         when Curvature     =>
            Da := Ok0 (C) * (2.0 * A * P - A * A * P1) / (P * P);

         when Critical      =>
            return Plain_Value * (4.0 * A - A * A * P1 / P);

         when Density_Scale =>
            case Dk.Kind is
               when Lambda     =>
                  return 0.0;

               when Constant_W =>
                  return Plain_Value * 3.0 * (1.0 + Dk.W) * A;

               when W0_Wa      =>
                  return
                    Plain_Value
                    * (3.0 * (1.0 + Dk.W0 + Dk.Wa) * A
                       - 3.0 * Dk.Wa * A * A);
            end case;
      end case;
      return -A * A * Da;
   end Dz;

   function Wrap
     (C     : Cosmology;
      Z     : Measured;
      R     : Correlation;
      K     : Kind_Of;
      Plain : Result) return Measured_Result
   is
      G, S : Gradient := [others => 0.0];
      Err  : Error := Check ("z", Z.Value);
   begin
      if Err.Kind = Ok then
         Err := Check_Std_Dev (Z.Std_Dev);
      end if;
      if Err.Kind /= Ok then
         return (False, Err);
      end if;
      if not Plain.Ok then
         return (False, Plain.Err);
      end if;
      G (1) := Dz (C, Z.Value, K, Plain.Value);
      S (1) := Z.Std_Dev;
      return (True, Make (Plain.Value, G, S, R, Z, 0.0, Real'Last, "z"));
   end Wrap;

   function Omega_Matter
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is (Wrap (C, Z, R, Matter, D.Omega_Matter (C, Z.Value)));

   function Omega_Dark_Energy
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is (Wrap (C, Z, R, Dark, D.Omega_Dark_Energy (C, Z.Value)));

   function Omega_Photon
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is (Wrap (C, Z, R, Photon, D.Omega_Photon (C, Z.Value)));

   function Omega_Neutrino
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is (Wrap (C, Z, R, Neutrino, D.Omega_Neutrino (C, Z.Value)));

   function Omega_Curvature
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is (Wrap (C, Z, R, Curvature, D.Omega_Curvature (C, Z.Value)));

   function Critical_Density
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is (Wrap (C, Z, R, Critical, D.Critical_Density (C, Z.Value)));

   function Dark_Energy_Density_Scale
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is
     (Wrap
        (C, Z, R, Density_Scale, D.Dark_Energy_Density_Scale (C, Z.Value)));

   function Dark_Energy_W
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is
      Err  : Error := Check ("z", Z.Value);
      Dk   : constant Dark_Energy := De (C);
      G, S : Gradient := [others => 0.0];
      W    : Real;
   begin
      if Err.Kind = Ok then
         Err := Check_Std_Dev (Z.Std_Dev);
      end if;
      if Err.Kind /= Ok then
         return (False, Err);
      end if;
      S (1) := Z.Std_Dev;
      case Dk.Kind is
         when Lambda     =>
            W := -1.0;

         when Constant_W =>
            W := Dk.W;

         when W0_Wa      =>
            W := Dk.W0 + Dk.Wa * (Z.Value / (1.0 + Z.Value));
            G (1) := Dk.Wa / ((1.0 + Z.Value) * (1.0 + Z.Value));
      end case;
      return (True, Make (W, G, S, R, Z, 0.0, Real'Last, "z"));
   end Dark_Energy_W;
end Ricemath_Cosmo.Uncertain_Density;
