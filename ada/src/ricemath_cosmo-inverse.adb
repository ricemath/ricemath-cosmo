package body Ricemath_Cosmo.Inverse
  with SPARK_Mode => Off --  Floating point bracket refinement.
is
   use M.Ops;
   function Refine
     (F                                                 :
        not null access function (Z : Real) return Result;
      Target, Lower, Upper, Low_Residual, High_Residual : Real) return Result
   is
      Lo                             : Real := Lower;
      Hi                             : Real := Upper;
      Fl                             : Real := Low_Residual;
      Fh                             : Real := High_Residual;
      Wl                             : Real := Fl;
      Wh                             : Real := Fh;
      Width, Secant, Dx, Z, Residual : Real;
      Side                           : Integer := 0;
      R                              : Result;
      function Nearer return Result
      is ((True, (if abs Fl <= abs Fh then Lo else Hi)));
   begin
      for Step in 0 .. 199 loop
         if Fh = 0.0 then
            return (True, Hi);
         end if;
         if Hi - Lo <= 2.0 * Real'Model_Epsilon * Hi then
            return Nearer;
         end if;
         Width := Ln_1P ((Hi - Lo) / (1.0 + Lo));
         Secant := Width * (-Wl / (Wh - Wl));
         Dx :=
           (if Step mod 4 /= 3 and then Secant > 0.0 and then Secant < Width
            then Secant
            else 0.5 * Width);
         Z := Lo + (1.0 + Lo) * Exp_M1 (Dx);
         if Z <= Lo or else Z >= Hi then
            return Nearer;
         end if;
         R := F (Z);
         if not R.Ok then
            return R;
         end if;
         Residual := R.Value - Target;
         if Residual = 0.0 then
            return (True, Z);
         end if;
         if Residual < 0.0 then
            Lo := Z;
            Fl := Residual;
            Wl := Residual;
            Wh := (if Side = -1 then Wh * 0.5 else Fh);
            Side := -1;
         else
            Hi := Z;
            Fh := Residual;
            Wh := Residual;
            Wl := (if Side = 1 then Wl * 0.5 else Fl);
            Side := 1;
         end if;
      end loop;
      return
        (False,
         No_Convergence_Error
           ("the inverse solver reached 200 refinement steps"));
   end Refine;
   function Solve_Rising
     (F : not null access function (Z : Real) return Result; Target : Real)
      return Result
   is
      R      : Result := F (0.0);
      Limit  : constant Real := Real (Long_Float'(1.0e12));
      Lo     : Real := 0.0;
      Hi     : Real := 1.0;
      Fl, Fh : Real;
   begin
      if not R.Ok then
         return R;
      end if;
      if Target < R.Value then
         return (False, No_Value_Error ("target is below the value at zero"));
      elsif Target = R.Value then
         return (True, 0.0);
      end if;
      Fl := R.Value - Target;
      R := F (Hi);
      if not R.Ok then
         return R;
      end if;
      Fh := R.Value - Target;
      while Fh < 0.0 loop
         if Hi = Limit then
            return
              (False,
               No_Value_Error
                 ("target is above the value at the search limit"));
         end if;
         Lo := Hi;
         Fl := Fh;
         Hi := Min (4.0 * Hi + 3.0, Limit);
         R := F (Hi);
         if not R.Ok then
            return R;
         end if;
         Fh := R.Value - Target;
      end loop;
      return Refine (F, Target, Lo, Hi, Fl, Fh);
   end Solve_Rising;
   function Redshift_At_Comoving_Distance
     (C : Cosmology; V : Real) return Result
   is
      E : constant Error := Check ("value", V);
      function F (Z : Real) return Result
      is (D.Comoving_Distance (C, Z));
   begin
      if E.Kind /= Ok then
         return (False, E);
      end if;
      return Solve_Rising (F'Access, V);
   end Redshift_At_Comoving_Distance;
   function Redshift_At_Luminosity_Distance
     (C : Cosmology; V : Real) return Result
   is
      E : constant Error := Check ("value", V);
      function F (Z : Real) return Result
      is (D.Luminosity_Distance (C, Z));
   begin
      if E.Kind /= Ok then
         return (False, E);
      end if;
      return Solve_Rising (F'Access, V);
   end Redshift_At_Luminosity_Distance;
   function Redshift_At_Distance_Modulus
     (C : Cosmology; V : Real) return Result
   is
      X : Real;
   begin
      if not Is_Finite (V) then
         return (False, Invalid_Input_Error ("value", "must be finite"));
      end if;
      X := Powf (10.0, (V - 25.0) / 5.0);
      if not Is_Finite (X) then
         return
           (False,
            No_Value_Error ("the distance from the modulus is not finite"));
      end if;
      return Redshift_At_Luminosity_Distance (C, X);
   end Redshift_At_Distance_Modulus;
end Ricemath_Cosmo.Inverse;
