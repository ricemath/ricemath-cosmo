with Ada.Numerics;
with Ricemath_Cosmo.Scale;
with Ricemath_Cosmo.Transverse;
with Ricemath_Cosmo.Volume;
with Ricemath_Cosmo.Distance;

package body Ricemath_Cosmo.Uncertain_Scale
  with SPARK_Mode => Off --  Floating point derivative formulas.
is
   use M.Ops;
   package Sc is new Ricemath_Cosmo.Scale (M);
   package Tr is new Ricemath_Cosmo.Transverse (M);
   package Vol is new Ricemath_Cosmo.Volume (M);
   package Dist is new Ricemath_Cosmo.Distance (M);

   Pi  : constant Real := Real (Long_Float'(Ada.Numerics.Pi));
   Kpc : constant Real := 1000.0 * Real (Constants_64.Arcminute_Rad);

   --  The plain value P with slope S in z, as a measured result.
   function Finish
     (P : Result; S : Real; Z : Measured; R : Correlation)
      return Measured_Result
   is
      G, W : Gradient := [others => 0.0];
   begin
      if not P.Ok then
         return (False, P.Err);
      end if;
      G (1) := S;
      W (1) := Z.Std_Dev;
      return (True, Make (P.Value, G, W, R, Z, 0.0, Real'Last, "z"));
   end Finish;

   function Distance_Modulus
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is
      B : constant Measured_Result := UX.Luminosity_Distance (C, Z, R);
      P : constant Result := Sc.Distance_Modulus (C, Z.Value);
      L : constant Result := Dist.Luminosity_Distance (C, Z.Value);
   begin
      if not B.Ok then
         return B;
      elsif not P.Ok or else not L.Ok then
         return Finish (P, 0.0, Z, R);
      end if;
      return Finish (P, 5.0 / Ln (10.0) * B.Out_Put.Grad (1) / L.Value, Z, R);
   end Distance_Modulus;

   function Proper_Kpc_Per_Arcmin
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is
      B : constant Measured_Result := UX.Angular_Diameter_Distance (C, Z, R);
      P : constant Result := Sc.Proper_Kpc_Per_Arcmin (C, Z.Value);
   begin
      if not B.Ok then
         return B;
      end if;
      return
        Finish (P, (if P.Ok then Kpc * B.Out_Put.Grad (1) else 0.0), Z, R);
   end Proper_Kpc_Per_Arcmin;

   function Comoving_Kpc_Per_Arcmin
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is
      B : constant Measured_Result :=
        UX.Transverse_Comoving_Distance (C, Z, R);
      P : constant Result := Sc.Comoving_Kpc_Per_Arcmin (C, Z.Value);
   begin
      if not B.Ok then
         return B;
      end if;
      return
        Finish (P, (if P.Ok then Kpc * B.Out_Put.Grad (1) else 0.0), Z, R);
   end Comoving_Kpc_Per_Arcmin;

   function Particle_Horizon
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is
      B : constant Measured_Result := UX.Comoving_Distance (C, Z, R);
      P : constant Result := Tr.Particle_Horizon (C, Z.Value);
   begin
      if not B.Ok then
         return B;
      end if;
      return Finish (P, (if P.Ok then -B.Out_Put.Grad (1) else 0.0), Z, R);
   end Particle_Horizon;

   function Comoving_Volume
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is
      B : constant Measured_Result := UX.Comoving_Distance (C, Z, R);
      T : constant Measured_Result :=
        UX.Transverse_Comoving_Distance (C, Z, R);
      P : constant Result := Vol.Comoving_Volume (C, Z.Value);
   begin
      if not B.Ok then
         return B;
      elsif not T.Ok then
         return T;
      end if;
      return
        Finish
          (P,
           (if P.Ok
            then 4.0 * Pi * T.Out_Put.Val**2 * B.Out_Put.Grad (1)
            else 0.0),
           Z,
           R);
   end Comoving_Volume;

   function Differential_Comoving_Volume
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is
      B  : constant Measured_Result := UX.Comoving_Distance (C, Z, R);
      T  : constant Measured_Result :=
        UX.Transverse_Comoving_Distance (C, Z, R);
      I  : constant Measured_Result := UX.Inv_E_Function (C, Z, R);
      P  : constant Result := Vol.Differential_Comoving_Volume (C, Z.Value);
      Dh : Real;
   begin
      if not B.Ok then
         return B;
      elsif not T.Ok then
         return T;
      elsif not I.Ok then
         return I;
      end if;
      Dh := Real (Constants_64.Speed_Of_Light_Km_S) / H0 (C);
      return
        Finish
          (P,
           (if P.Ok
            then
              Dh
              * I.Out_Put.Grad (1)
              * T.Out_Put.Val**2
              + 2.0 * T.Out_Put.Val * T.Out_Put.Grad (1) * B.Out_Put.Grad (1)
            else 0.0),
           Z,
           R);
   end Differential_Comoving_Volume;
end Ricemath_Cosmo.Uncertain_Scale;
