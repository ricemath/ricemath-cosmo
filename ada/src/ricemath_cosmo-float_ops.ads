--  Float helpers of the Rust Float trait (src/float.rs) for any Real.
--  Math functions come from Ada.Numerics.Generic_Elementary_Functions, so
--  results agree with Rust within fixture tolerances, not bit for bit.

generic
   type Real is digits <>;
package Ricemath_Cosmo.Float_Ops with
    SPARK_Mode => Off  --  float arithmetic and elementary functions
is

   function From_F64 (V : Long_Float) return Real;
   function To_F64 (X : Real) return Long_Float;
   function Is_Nan (X : Real) return Boolean;
   function Is_Finite (X : Real) return Boolean;
   function Abs_Of (X : Real) return Real;
   function Min (X, Y : Real) return Real;
   function Max (X, Y : Real) return Real;
   function Sqrt (X : Real) return Real;
   function Cbrt (X : Real) return Real;
   function Exp (X : Real) return Real;
   function Exp_M1 (X : Real) return Real;
   function Ln (X : Real) return Real;
   function Ln_1P (X : Real) return Real;
   function Log10 (X : Real) return Real;
   function Powf (X, E : Real) return Real;
   function Sin (X : Real) return Real;
   function Cos (X : Real) return Real;
   function Sinh (X : Real) return Real;
   function Cosh (X : Real) return Real;
   function Asin (X : Real) return Real;
   function Asinh (X : Real) return Real;

end Ricemath_Cosmo.Float_Ops;
