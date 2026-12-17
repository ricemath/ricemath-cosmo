with Ricemath_Cosmo.Inverse;
with Ricemath_Cosmo.Time;

package body Ricemath_Cosmo.Inverse_Time
  with SPARK_Mode => Off --  Floating point inverse times.
is
   package I is new Ricemath_Cosmo.Inverse (M);
   package T is new Ricemath_Cosmo.Time (M);
   function Compute (C : Cosmology; V : Real; Is_Age : Boolean) return Result
   is
      E : constant Error := Check ("value", V, Is_Age);
      function F (Z : Real) return Result is
         R : Result :=
           (if Is_Age then T.Age (C, Z) else T.Lookback_Time (C, Z));
      begin
         if Is_Age and then R.Ok then
            R.Value := -R.Value;
         end if;
         return R;
      end F;
   begin
      if E.Kind /= Ok then
         return (False, E);
      end if;
      return I.Solve_Rising (F'Access, (if Is_Age then -V else V));
   end Compute;
   function Redshift_At_Lookback_Time (C : Cosmology; V : Real) return Result
   is (Compute (C, V, False));
   function Redshift_At_Age (C : Cosmology; V : Real) return Result
   is (Compute (C, V, True));
end Ricemath_Cosmo.Inverse_Time;
