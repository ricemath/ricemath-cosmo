with Ricemath_Cosmo.Recombination;
with Ricemath_Cosmo.Time;
with Ricemath_Cosmo.Transverse;

package body Ricemath_Cosmo.Uncertain_Fits
  with SPARK_Mode => Off --  Floating point derivative formulas.
is
   use M.Ops;
   package Rc is new Ricemath_Cosmo.Recombination (M);
   package T is new Ricemath_Cosmo.Time (M);
   package Tr is new Ricemath_Cosmo.Transverse (M);

   --  A value with its derivatives in the two densities.
   type Dual is record
      V, B, M : Real := 0.0;
   end record;

   function K (X : Real) return Dual
   is (V => X, B => 0.0, M => 0.0);

   function "+" (A, B : Dual) return Dual
   is (A.V + B.V, A.B + B.B, A.M + B.M);

   function "*" (A, B : Dual) return Dual
   is (A.V * B.V, A.B * B.V + A.V * B.B, A.M * B.V + A.V * B.M);

   function "/" (A, B : Dual) return Dual
   is (A.V / B.V,
       (A.B * B.V - A.V * B.B) / (B.V * B.V),
       (A.M * B.V - A.V * B.M) / (B.V * B.V));

   --  X ** E for a dual X and a dual exponent, through exp (E ln X).
   function Pow (X, E : Dual) return Dual is
      L : constant Dual := (Ln (X.V), X.B / X.V, X.M / X.V);
      P : constant Dual := E * L;
      V : constant Real := Exp (P.V);
   begin
      return (V, V * P.B, V * P.M);
   end Pow;

   function Run
     (Bh, Mh : Measured; R : Correlation; Drag : Boolean)
      return Measured_Result
   is
      Err  : Error := Check_Std_Dev (Bh.Std_Dev);
      P    : constant Result :=
        (if Drag
         then Rc.Drag_Redshift_Eh98 (Bh.Value, Mh.Value)
         else Rc.Recombination_Redshift_Hs96 (Bh.Value, Mh.Value));
      B    : constant Dual := (Bh.Value, 1.0, 0.0);
      Mm   : constant Dual := (Mh.Value, 0.0, 1.0);
      One  : constant Dual := K (1.0);
      F    : Dual;
      G, W : Gradient := [others => 0.0];
      O    : Output;
      Hi_M : constant Real := (if Drag then 0.25 else 0.64);
   begin
      if Err.Kind = Ok then
         Err := Check_Std_Dev (Mh.Std_Dev);
      end if;
      if Err.Kind /= Ok then
         return (False, Err);
      elsif not P.Ok then
         return (False, P.Err);
      end if;
      if Drag then
         declare
            B1 : constant Dual :=
              K (0.313)
              * Pow (Mm, K (-0.419))
              * (One + K (0.607) * Pow (Mm, K (0.674)));
            B2 : constant Dual := K (0.238) * Pow (Mm, K (0.223));
         begin
            F :=
              K (1291.0)
              * Pow (Mm, K (0.251))
              / (One + K (0.659) * Pow (Mm, K (0.828)))
              * (One + B1 * Pow (B, B2));
         end;
      else
         declare
            G1 : constant Dual :=
              K (0.0783)
              * Pow (B, K (-0.238))
              / (One + K (39.5) * Pow (B, K (0.763)));
            G2 : constant Dual :=
              K (0.560) / (One + K (21.1) * Pow (B, K (1.81)));
         begin
            F :=
              K (1048.0)
              * (One + K (0.00124) * Pow (B, K (-0.738)))
              * (One + G1 * Pow (Mm, G2));
         end;
      end if;
      G (1) := F.B;
      G (2) := F.M;
      W (1) := Bh.Std_Dev;
      W (2) := Mh.Std_Dev;
      O := Make (P.Value, G, W, R, Bh, 0.0025, 0.25, "baryon_h2");
      if O.Note = No_Note then
         O := Make (P.Value, G, W, R, Mh, 0.025, Hi_M, "matter_h2");
      end if;
      return (True, O);
   end Run;

   function Recombination_Redshift_Hs96
     (Baryon_H2, Matter_H2 : Measured; R : Correlation := Identity)
      return Measured_Result
   is (Run (Baryon_H2, Matter_H2, R, False));

   function Drag_Redshift_Eh98
     (Baryon_H2, Matter_H2 : Measured; R : Correlation := Identity)
      return Measured_Result
   is (Run (Baryon_H2, Matter_H2, R, True));

   function Scaled (Val : Real; H0 : Measured) return Measured_Result is
      Err  : constant Error := Check_Std_Dev (H0.Std_Dev);
      G, W : Gradient := [others => 0.0];
   begin
      if Err.Kind /= Ok then
         return (False, Err);
      end if;
      G (1) := -Val / H0.Value;
      W (1) := H0.Std_Dev;
      return (True, Make (Val, G, W, Identity, H0, 0.0, Real'Last, "h0"));
   end Scaled;

   function Hubble_Time (C : Cosmology; H0 : Measured) return Measured_Result
   is (Scaled (T.Hubble_Time (C), H0));

   function Hubble_Distance
     (C : Cosmology; H0 : Measured) return Measured_Result
   is (Scaled (Tr.Hubble_Distance (C), H0));
end Ricemath_Cosmo.Uncertain_Fits;
