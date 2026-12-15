with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Unchecked_Conversion;

package body Ricemath_Cosmo.Float_Ops
  with SPARK_Mode => Off
is

   pragma Validity_Checks (Off);
   package EF is new Ada.Numerics.Generic_Elementary_Functions (Real);

   type Bits is mod 2**64;
   function Decode is new Ada.Unchecked_Conversion (Bits, Long_Float);
   Nan      : constant Real := Real (Decode (16#7FF8_0000_0000_0000#));
   Infinity : constant Real := Real (Decode (16#7FF0_0000_0000_0000#));
   function From_F64 (V : Long_Float) return Real
   is (Real (V));
   function To_F64 (X : Real) return Long_Float
   is (Long_Float (X));
   function Is_Nan (X : Real) return Boolean
   is (X /= X);
   function Is_Finite (X : Real) return Boolean
   is (X = X and then X >= Real'First and then X <= Real'Last);
   function Abs_Of (X : Real) return Real
   is (abs X);

   --  Rust min and max return the other operand when one is NaN.
   function Min (X, Y : Real) return Real
   is (if Is_Nan (X) then Y elsif Is_Nan (Y) then X elsif X < Y then X else Y);
   function Max (X, Y : Real) return Real
   is (if Is_Nan (X) then Y elsif Is_Nan (Y) then X elsif X > Y then X else Y);
   function Sqrt (X : Real) return Real
   is (if Is_Nan (X) or else X < 0.0 then Nan else EF.Sqrt (X));
   function Cbrt (X : Real) return Real is
      Y : Real;
   begin
      if Is_Nan (X) or else X = 0.0 or else not Is_Finite (X) then
         return X;
      end if;
      Y := EF."**" (abs X, 1.0 / 3.0);
      Y := Y - (Y * Y * Y - abs X) / (3.0 * Y * Y);  --  one Newton step
      return (if X < 0.0 then -Y else Y);
   end Cbrt;
   function Exp (X : Real) return Real is
   begin
      return (if Is_Nan (X) then X else EF.Exp (X));
   exception
      when Constraint_Error =>
         return (if X > 0.0 then Infinity else 0.0);
   end Exp;
   function Exp_M1 (X : Real) return Real is
      U : Real;
   begin
      if Is_Nan (X) or else X = 0.0 then
         return X;
      elsif abs X > 0.5 then
         return Exp (X) - 1.0;
      end if;
      U := Exp (X);
      return (if U = 1.0 then X else (U - 1.0) * X / EF.Log (U));
   end Exp_M1;
   function Ln (X : Real) return Real
   is (if Is_Nan (X) or else X < 0.0
       then Nan
       elsif X = 0.0
       then -(Infinity)
       else EF.Log (X));
   function Ln_1P (X : Real) return Real
   is (if Is_Nan (X) or else X < -1.0
       then Nan
       elsif 1.0 + X = 1.0
       then X
       elsif X = -1.0
       then -(Infinity)
       else EF.Log (1.0 + X) * X / (1.0 + X - 1.0));
   function Log10 (X : Real) return Real
   is (if Is_Nan (X) or else X < 0.0
       then Nan
       elsif X = 0.0
       then -(Infinity)
       else EF.Log (X, 10.0));
   function Powf (X, E : Real) return Real is
   begin
      if E = 0.0 then
         return 1.0;
      elsif Is_Nan (X) or else Is_Nan (E) then
         return Nan;
      elsif X = 0.0 and then E < 0.0 then
         return Infinity;
      end if;
      return EF."**" (X, E);
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Nan;
   end Powf;
   function Sin (X : Real) return Real
   is (if Is_Finite (X) then EF.Sin (X) else Nan);
   function Cos (X : Real) return Real
   is (if Is_Finite (X) then EF.Cos (X) else Nan);
   function Sinh (X : Real) return Real
   is (if Is_Nan (X) then X else EF.Sinh (X));
   function Cosh (X : Real) return Real
   is (if Is_Nan (X) then X else EF.Cosh (X));
   function Asin (X : Real) return Real
   is (if Is_Nan (X) or else abs X > 1.0 then Nan else EF.Arcsin (X));
   function Asinh (X : Real) return Real
   is (if Is_Nan (X) then X else EF.Arcsinh (X));

end Ricemath_Cosmo.Float_Ops;
