with Ada.Numerics;

package body Ricemath_Cosmo.Distance
  with SPARK_Mode => Off --  Floating point distance integrals.
is
   use M.Ops;
   function Compute (C : Cosmology; Z : Real; Mode : Natural) return Result is
      E             : constant Error := Check ("z", Z);
      function F (X : Real) return Real is
         A : constant Real := Exp (-X);
         P : constant Real := Scaled_E2 (C, A);
      begin
         return (if P > 0.0 then A / Sqrt (P) else Sqrt (-1.0));
      end F;
      Chi           : Result;
      X, U, T, S, D : Real;
   begin
      if E.Kind /= Ok then
         return (False, E);
      end if;
      Chi := Integrate (F'Access, 0.0, Ln_1P (Z));
      if not Chi.Ok then
         return Chi;
      end if;
      X := Chi.Value;
      if Mode /= 0 then
         U := Ok0 (C) * X * X;
         S := 1.0;
         if U > 0.0 then
            T := Sqrt (U);
            S := Sinh (T) / T;
         elsif U < 0.0 then
            T := Sqrt (-U);
            if T >= Real (Long_Float'(Ada.Numerics.Pi)) then
               return
                 (False,
                  No_Value_Error
                    ("the point is at or beyond the antipode"
                     & " of the closed model"));
            end if;
            S := Sin (T) / T;
         end if;
         X := X * S;
      end if;
      D := (Real (Constants_64.Speed_Of_Light_Km_S) / H0 (C)) * X;
      if Mode = 1 then
         D := D * (1.0 + Z);
      elsif Mode = 2 then
         D := D / (1.0 + Z);
      end if;
      return Value (D);
   end Compute;
   function Comoving_Distance (C : Cosmology; Z : Real) return Result
   is (Compute (C, Z, 0));
   function Luminosity_Distance (C : Cosmology; Z : Real) return Result
   is (Compute (C, Z, 1));
   function Angular_Diameter_Distance (C : Cosmology; Z : Real) return Result
   is (Compute (C, Z, 2));
   function Transverse_Comoving_Distance
     (C : Cosmology; Z : Real) return Result
   is (Compute (C, Z, 3));
end Ricemath_Cosmo.Distance;
