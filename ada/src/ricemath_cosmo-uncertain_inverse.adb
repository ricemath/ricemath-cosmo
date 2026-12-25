with Ada.Numerics;
with Ricemath_Cosmo.Inverse;
with Ricemath_Cosmo.Inverse_Time;
with Ricemath_Cosmo.Transverse;
with Ricemath_Cosmo.Volume;

package body Ricemath_Cosmo.Uncertain_Inverse
  with SPARK_Mode => Off --  Floating point derivative formulas.
is
   use M.Ops;
   package Inv is new Ricemath_Cosmo.Inverse (M);
   package Invt is new Ricemath_Cosmo.Inverse_Time (M);
   package Tr is new Ricemath_Cosmo.Transverse (M);
   package Vol is new Ricemath_Cosmo.Volume (M);

   Pi : constant Real := Real (Long_Float'(Ada.Numerics.Pi));

   type Kind_Of is (K_Dc, K_Dl, K_Dmod, K_Lookback, K_Age);

   --  Forward form of kind K at the exact redshift Z.
   function Forward
     (C : Cosmology; Z : Real; K : Kind_Of) return Measured_Result
   is
      X : constant Measured := (Value => Z, Std_Dev => 0.0);
   begin
      case K is
         when K_Dc       =>
            return UX.Comoving_Distance (C, X);

         when K_Dl       =>
            return UX.Luminosity_Distance (C, X);

         when K_Dmod     =>
            return US.Distance_Modulus (C, X);

         when K_Lookback =>
            return UX.Lookback_Time (C, X);

         when K_Age      =>
            return UX.Age (C, X);
      end case;
   end Forward;

   function Run
     (C : Cosmology; V : Measured; R : Correlation; K : Kind_Of)
      return Measured_Result
   is
      Err  : constant Error := Check_Std_Dev (V.Std_Dev);
      P    : Result;
      F    : Measured_Result;
      G, W : Gradient := [others => 0.0];
   begin
      if Err.Kind /= Ok then
         return (False, Err);
      end if;
      case K is
         when K_Dc       =>
            P := Inv.Redshift_At_Comoving_Distance (C, V.Value);

         when K_Dl       =>
            P := Inv.Redshift_At_Luminosity_Distance (C, V.Value);

         when K_Dmod     =>
            P := Inv.Redshift_At_Distance_Modulus (C, V.Value);

         when K_Lookback =>
            P := Invt.Redshift_At_Lookback_Time (C, V.Value);

         when K_Age      =>
            P := Invt.Redshift_At_Age (C, V.Value);
      end case;
      if not P.Ok then
         return (False, P.Err);
      end if;
      F := Forward (C, P.Value, K);
      if not F.Ok then
         return F;
      elsif F.Out_Put.Grad (1) = 0.0 then
         return
           (False,
            No_Value_Error ("the forward function is flat at the answer"));
      end if;
      G (1) := 1.0 / F.Out_Put.Grad (1);
      W (1) := V.Std_Dev;
      return
        (True,
         Make
           (P.Value,
            G,
            W,
            R,
            V,
            (if K = K_Dmod then -Real'Last else 0.0),
            Real'Last,
            "value"));
   end Run;

   function Redshift_At_Comoving_Distance
     (C : Cosmology; V : Measured; R : Correlation := Identity)
      return Measured_Result
   is (Run (C, V, R, K_Dc));

   function Redshift_At_Luminosity_Distance
     (C : Cosmology; V : Measured; R : Correlation := Identity)
      return Measured_Result
   is (Run (C, V, R, K_Dl));

   function Redshift_At_Distance_Modulus
     (C : Cosmology; V : Measured; R : Correlation := Identity)
      return Measured_Result
   is (Run (C, V, R, K_Dmod));

   function Redshift_At_Lookback_Time
     (C : Cosmology; V : Measured; R : Correlation := Identity)
      return Measured_Result
   is (Run (C, V, R, K_Lookback));

   function Redshift_At_Age
     (C : Cosmology; V : Measured; R : Correlation := Identity)
      return Measured_Result
   is (Run (C, V, R, K_Age));

   --  The two-input result: value P with slopes S1 and S2.
   function Finish2
     (P : Result; S1, S2 : Real; Z1, Z2 : Measured; R : Correlation)
      return Measured_Result
   is
      G, W : Gradient := [others => 0.0];
      O    : Output;
   begin
      if not P.Ok then
         return (False, P.Err);
      end if;
      G (1) := S1;
      G (2) := S2;
      W (1) := Z1.Std_Dev;
      W (2) := Z2.Std_Dev;
      O := Make (P.Value, G, W, R, Z1, 0.0, Real'Last, "z1");
      if O.Note = No_Note then
         O := Make (P.Value, G, W, R, Z2, 0.0, Real'Last, "z2");
      end if;
      return (True, O);
   end Finish2;

   --  Slopes of D_C(z) at both ends; the end that fails gives its error.
   function Ends
     (C      : Cosmology;
      Z1, Z2 : Measured;
      R      : Correlation;
      D1, D2 : out Measured_Result) return Error
   is
      Err : Error := Check_Std_Dev (Z1.Std_Dev);
   begin
      if Err.Kind = Ok then
         Err := Check_Std_Dev (Z2.Std_Dev);
      end if;
      D1 := UX.Comoving_Distance (C, (Z1.Value, 0.0), R);
      D2 := UX.Comoving_Distance (C, (Z2.Value, 0.0), R);
      return Err;
   end Ends;

   function Comoving_Distance_Between
     (C : Cosmology; Z1, Z2 : Measured; R : Correlation := Identity)
      return Measured_Result
   is
      D1, D2 : Measured_Result;
      Err    : constant Error := Ends (C, Z1, Z2, R, D1, D2);
      P      : constant Result :=
        Tr.Comoving_Distance_Between (C, Z1.Value, Z2.Value);
   begin
      if Err.Kind /= Ok then
         return (False, Err);
      elsif not P.Ok then
         return (False, P.Err);
      end if;
      return Finish2 (P, -D1.Out_Put.Grad (1), D2.Out_Put.Grad (1), Z1, Z2, R);
   end Comoving_Distance_Between;

   function Angular_Diameter_Distance_Between
     (C : Cosmology; Z1, Z2 : Measured; R : Correlation := Identity)
      return Measured_Result
   is
      D1, D2 : Measured_Result;
      Err    : constant Error := Ends (C, Z1, Z2, R, D1, D2);
      P      : constant Result :=
        Tr.Angular_Diameter_Distance_Between (C, Z1.Value, Z2.Value);
      Pc     : constant Result :=
        Tr.Comoving_Distance_Between (C, Z1.Value, Z2.Value);
      Dh     : constant Real :=
        Real (Constants_64.Speed_Of_Light_Km_S) / H0 (C);
      Q, Ck  : Real;
      Y      : Real;
   begin
      if Err.Kind /= Ok then
         return (False, Err);
      elsif not P.Ok then
         return (False, P.Err);
      elsif not Pc.Ok then
         return (False, Pc.Err);
      end if;
      Q := Ok0 (C) * (Pc.Value / Dh)**2;
      Ck :=
        (if Q > 0.0
         then Cosh (Sqrt (Q))
         elsif Q < 0.0
         then Cos (Sqrt (-Q))
         else 1.0);
      Y := 1.0 + Z2.Value;
      return
        Finish2
          (P,
           -D1.Out_Put.Grad (1) * Ck / Y,
           D2.Out_Put.Grad (1) * Ck / Y - P.Value / Y,
           Z1,
           Z2,
           R);
   end Angular_Diameter_Distance_Between;

   function Comoving_Volume_Between
     (C : Cosmology; Z1, Z2 : Measured; R : Correlation := Identity)
      return Measured_Result
   is
      D1, D2 : Measured_Result;
      Err    : constant Error := Ends (C, Z1, Z2, R, D1, D2);
      P      : constant Result :=
        Vol.Comoving_Volume_Between (C, Z1.Value, Z2.Value);
      M1     : constant Result :=
        Tr.Transverse_Comoving_Distance (C, Z1.Value);
      M2     : constant Result :=
        Tr.Transverse_Comoving_Distance (C, Z2.Value);
   begin
      if Err.Kind /= Ok then
         return (False, Err);
      elsif not P.Ok then
         return (False, P.Err);
      elsif not M1.Ok then
         return (False, M1.Err);
      elsif not M2.Ok then
         return (False, M2.Err);
      end if;
      return
        Finish2
          (P,
           -4.0 * Pi * M1.Value**2 * D1.Out_Put.Grad (1),
           4.0 * Pi * M2.Value**2 * D2.Out_Put.Grad (1),
           Z1,
           Z2,
           R);
   end Comoving_Volume_Between;
end Ricemath_Cosmo.Uncertain_Inverse;
