with Ricemath_Cosmo.Distance;
with Ricemath_Cosmo.Hubble;
with Ricemath_Cosmo.Time;

package body Ricemath_Cosmo.Uncertain_Distance
  with SPARK_Mode => Off --  Floating point derivative formulas.
is
   use M.Ops;
   package H is new Ricemath_Cosmo.Hubble (M);
   package Dist is new Ricemath_Cosmo.Distance (M);
   package T is new Ricemath_Cosmo.Time (M);

   type Kind_Of is
     (K_E, K_Inv_E, K_H, K_Dc, K_Dl, K_Da, K_Dm, K_Lookback, K_Age);

   --  Cosine-like factor of the transverse distance: d D_M / d D_C = cosK.
   function Cos_K (C : Cosmology; Chi : Real) return Real is
      Q : constant Real := Ok0 (C) * Chi * Chi;
   begin
      if Q > 0.0 then
         return Cosh (Sqrt (Q));
      elsif Q < 0.0 then
         return Cos (Sqrt (-Q));
      else
         return 1.0;
      end if;
   end Cos_K;

   function Run
     (C : Cosmology; Z : Measured; R : Correlation; K : Kind_Of)
      return Measured_Result
   is
      Err                      : Error := Check ("z", Z.Value);
      P                        : Result;
      G, S                     : Gradient := [others => 0.0];
      Y, A, Pz, Sq, Ev, Es, Ie : Real;
      Dh, Dm, Dms, Slope       : Real;
   begin
      if Err.Kind = Ok then
         Err := Check_Std_Dev (Z.Std_Dev);
      end if;
      if Err.Kind /= Ok then
         return (False, Err);
      end if;
      case K is
         when K_E        =>
            P := H.E_Function (C, Z.Value);

         when K_Inv_E    =>
            P := H.Inv_E_Function (C, Z.Value);

         when K_H        =>
            P := H.Hubble_Parameter (C, Z.Value);

         when K_Dc       =>
            P := Dist.Comoving_Distance (C, Z.Value);

         when K_Dl       =>
            P := Dist.Luminosity_Distance (C, Z.Value);

         when K_Da       =>
            P := Dist.Angular_Diameter_Distance (C, Z.Value);

         when K_Dm       =>
            P := Dist.Transverse_Comoving_Distance (C, Z.Value);

         when K_Lookback =>
            P := T.Lookback_Time (C, Z.Value);

         when K_Age      =>
            P := T.Age (C, Z.Value);
      end case;
      if not P.Ok then
         return (False, P.Err);
      end if;
      --  The plain call proved P(a) > 0 here.
      Y := 1.0 + Z.Value;
      A := 1.0 / Y;
      Pz := Scaled_E2 (C, A);
      Sq := Sqrt (Pz);
      Ev := Y * Y * Sq;
      Es := 2.0 * Y * Sq - UD.Dp (C, A) / (2.0 * Sq);
      Ie := 1.0 / Ev;
      Dh := Real (Constants_64.Speed_Of_Light_Km_S) / H0 (C);
      case K is
         when K_E                =>
            Slope := Es;

         when K_Inv_E            =>
            Slope := -Es / (Ev * Ev);

         when K_H                =>
            Slope := H0 (C) * Es;

         when K_Dc               =>
            Slope := Dh * Ie;

         when K_Lookback         =>
            Slope := T.Hubble_Time (C) * Ie / Y;

         when K_Age              =>
            Slope := -(T.Hubble_Time (C) * Ie / Y);

         when K_Dl | K_Da | K_Dm =>
            declare
               Dc : constant Result := Dist.Comoving_Distance (C, Z.Value);
               Tm : constant Result :=
                 Dist.Transverse_Comoving_Distance (C, Z.Value);
            begin
               if not Dc.Ok then
                  return (False, Dc.Err);
               elsif not Tm.Ok then
                  return (False, Tm.Err);
               end if;
               Dm := Tm.Value;
               Dms := Dh * Ie * Cos_K (C, Dc.Value / Dh);
            end;
            case K is
               when K_Dl   =>
                  Slope := Dm + Y * Dms;

               when K_Da   =>
                  Slope := Dms / Y - Dm / (Y * Y);

               when others =>
                  Slope := Dms;
            end case;
      end case;
      G (1) := Slope;
      S (1) := Z.Std_Dev;
      return (True, Make (P.Value, G, S, R, Z, 0.0, Real'Last, "z"));
   end Run;

   function E_Function
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is (Run (C, Z, R, K_E));

   function Inv_E_Function
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is (Run (C, Z, R, K_Inv_E));

   function Hubble_Parameter
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is (Run (C, Z, R, K_H));

   function Comoving_Distance
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is (Run (C, Z, R, K_Dc));

   function Transverse_Comoving_Distance
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is (Run (C, Z, R, K_Dm));

   function Luminosity_Distance
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is (Run (C, Z, R, K_Dl));

   function Angular_Diameter_Distance
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is (Run (C, Z, R, K_Da));

   function Lookback_Time
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is (Run (C, Z, R, K_Lookback));

   function Age
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is (Run (C, Z, R, K_Age));
end Ricemath_Cosmo.Uncertain_Distance;
