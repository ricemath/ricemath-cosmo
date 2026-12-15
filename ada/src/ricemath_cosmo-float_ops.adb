with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Cosmo.Float_Ops
  with SPARK_Mode => Off
is

   package EF is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Nan : constant Real := Real'Base (0.0) / Real'Base (0.0)
   with Warnings => Off;

   function From_F64 (V : Long_Float) return Real is (Real (V));
   function To_F64 (X : Real) return Long_Float is (Long_Float (X));
   function Is_Nan (X : Real) return Boolean is (X /= X);

   function Is_Finite (X : Real) return Boolean
   is (X = X and then X >= Real'First and then X <= Real'Last);

   function Abs_Of (X : Real) return Real is (abs X);

   --  Rust min and max return the other operand when one is NaN.
   function Min (X, Y : Real) return Real
   is (if Is_Nan (X) then Y elsif Is_Nan (Y) then X elsif X < Y then X else Y);

   function Max (X, Y : Real) return Real
   is (if Is_Nan (X) then Y elsif Is_Nan (Y) then X elsif X > Y then X else Y);

   function Sqrt (X : Real) return Real is
   begin
      if Is_Nan (X) or else X < 0.0 then
         return Nan;
      end if;
      return EF.Sqrt (X);
   end Sqrt;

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
      if Is_Nan (X) then
         return X;
      elsif X > 709.0 then
         return Real'Last * 2.0;
      elsif X < -745.0 then
         return 0.0;
      end if;
      return EF.Exp (X);
   exception
      when Constraint_Error =>
         return (if X > 0.0 then Real'Last * 2.0 else 0.0);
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
      if U = 1.0 then
         return X;
      end if;
      return (U - 1.0) * X / EF.Log (U);
   end Exp_M1;

   function Ln (X : Real) return Real is
   begin
      if Is_Nan (X) or else X < 0.0 then
         return Nan;
      elsif X = 0.0 then
         return -(Real'Last * 2.0);
      end if;
      return EF.Log (X);
   end Ln;

   function Ln_1P (X : Real) return Real is
      U : constant Real := 1.0 + X;
   begin
      if Is_Nan (X) or else X < -1.0 then
         return Nan;
      elsif U = 1.0 then
         return X;
      elsif X = -1.0 then
         return -(Real'Last * 2.0);
      end if;
      return EF.Log (U) * X / (U - 1.0);
   end Ln_1P;

   function Log10 (X : Real) return Real is
   begin
      if Is_Nan (X) or else X < 0.0 then
         return Nan;
      elsif X = 0.0 then
         return -(Real'Last * 2.0);
      end if;
      return EF.Log (X, 10.0);
   end Log10;

   function Powf (X, E : Real) return Real is
   begin
      if E = 0.0 then
         return 1.0;
      end if;
      if Is_Nan (X) or else Is_Nan (E) then
         return Nan;
      end if;
      if X = 0.0 and then E < 0.0 then
         return Real'Last * 2.0;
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
