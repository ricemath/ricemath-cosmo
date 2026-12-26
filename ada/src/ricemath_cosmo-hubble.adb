package body Ricemath_Cosmo.Hubble
  with SPARK_Mode => Off --  Floating point expansion rates.
is
   use M.Ops;
   --  Y * Y * Sqrt (P); when Y * Y overflows, (Y * Sqrt (P)) * Y is used.
   function E_Of (Y, P : Real) return Real is
      Y2 : constant Real := Y * Y;
   begin
      if Is_Finite (Y2) then
         return Y2 * Sqrt (P);
      end if;
      return (Y * Sqrt (P)) * Y;
   end E_Of;
   function Compute (C : Cosmology; Z : Real; Mode : Natural) return Result is
      E    : constant Error := Check ("z", Z);
      Y, P : Real;
   begin
      if E.Kind /= Ok then
         return (False, E);
      end if;
      Y := 1.0 + Z;
      P := Scaled_E2 (C, 1.0 / Y);
      if not (P > 0.0) then
         return
           (False,
            No_Value_Error ("E(z)^2 is not greater than 0 at this redshift"));
      end if;
      case Mode is
         when 0      =>
            return Value (E_Of (Y, P));

         when 1      =>
            return Value (1.0 / E_Of (Y, P));

         when others =>
            return Value (H0 (C) * (Y * Y * Sqrt (P)));
      end case;
   end Compute;
   function E_Function (C : Cosmology; Z : Real) return Result
   is (Compute (C, Z, 0));
   function Inv_E_Function (C : Cosmology; Z : Real) return Result
   is (Compute (C, Z, 1));
   function Hubble_Parameter (C : Cosmology; Z : Real) return Result
   is (Compute (C, Z, 2));
end Ricemath_Cosmo.Hubble;
