--  SPARK_Mode Off: the instances do float arithmetic.
with Ricemath_Cosmo.Constants_64;

generic
   type Real is digits <>;
package Ricemath_Cosmo.Generic_Types with SPARK_Mode => Off is

   --  A constant that Rust builds from an f64 is built as Real (C64).
   function C (Value : Long_Float) return Real
   is (Real (Value));

   Speed_Of_Light_M_S : constant Real :=
     Real (Ricemath_Cosmo.Constants_64.Speed_Of_Light_M_S);
   Megaparsec_M       : constant Real :=
     Real (Ricemath_Cosmo.Constants_64.Megaparsec_M);

   type Radiation is record
      T_Cmb0 : Real := 0.0;
      N_Eff  : Real := 0.0;
   end record;

   Radiation_None : constant Radiation := (T_Cmb0 => 0.0, N_Eff => 0.0);

   type Dark_Energy (Kind : Dark_Energy_Kind := Lambda) is record
      case Kind is
         when Lambda =>
            null;

         when Constant_W =>
            W : Real := -1.0;

         when W0_Wa =>
            W0, Wa : Real := 0.0;
      end case;
   end record;

   type Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Value : Real := 0.0;

         when False =>
            Err : Error;
      end case;
   end record;

   function Table_Value (Index : Positive) return Real
   is (Real (Ricemath_Cosmo.Constants_64.Table (Index).Value));

end Ricemath_Cosmo.Generic_Types;
