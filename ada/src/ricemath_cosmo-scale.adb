with Ricemath_Cosmo.Distance;

package body Ricemath_Cosmo.Scale
  with SPARK_Mode => Off --  Floating point angular scales and magnitudes.
is
   package D is new Ricemath_Cosmo.Distance (M);
   use M.Ops;
   function Distance_Modulus (C : Cosmology; Z : Real) return Result is
      R : constant Result := D.Luminosity_Distance (C, Z);
   begin
      if not R.Ok then
         return R;
      elsif R.Value > 0.0 then
         return Value (5.0 * Log10 (R.Value) + 25.0);
      end if;
      return
        (False,
         No_Value_Error ("the luminosity distance is not greater than 0"));
   end Distance_Modulus;
   function Length (C : Cosmology; Z : Real; Proper : Boolean) return Result is
      Kpc : constant Real := 1000.0 * Real (Constants_64.Arcminute_Rad);
      R   : constant Result :=
        (if Proper
         then D.Angular_Diameter_Distance (C, Z)
         else D.Transverse_Comoving_Distance (C, Z));
   begin
      if not R.Ok then
         return R;
      end if;
      return Value (R.Value * Kpc);
   end Length;
   function Proper_Kpc_Per_Arcmin (C : Cosmology; Z : Real) return Result
   is (Length (C, Z, True));
   function Comoving_Kpc_Per_Arcmin (C : Cosmology; Z : Real) return Result
   is (Length (C, Z, False));
end Ricemath_Cosmo.Scale;
