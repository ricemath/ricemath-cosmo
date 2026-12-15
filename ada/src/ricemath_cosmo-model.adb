package body Ricemath_Cosmo.Model
  with SPARK_Mode => Off --  Floating point model and quadrature.
is
   pragma Validity_Checks (Off);
   use Ops;
   function Check
     (Name : String; X : Real; Positive : Boolean := False) return Error is
   begin
      if not Is_Finite (X) then
         return Invalid_Input_Error (Name, "must be finite");
      elsif Positive and then X <= 0.0 then
         return Invalid_Input_Error (Name, "must be greater than 0");
      elsif not Positive and then X < 0.0 then
         return Invalid_Input_Error (Name, "must be at least 0");
      end if;
      return (Kind => Ok);
   end Check;
   function Value (X : Real) return Result is
   begin
      if Is_Finite (X) then
         return (True, X);
      end if;
      return
        (False,
         No_Value_Error ("the result is not a finite value of the type"));
   end Value;
   function Create
     (H0, Om0, Ode0 : Real; De : Dark_Energy; Rad : Radiation; Flat : Boolean)
      return Model_Result
   is
      C : Cosmology;
      E : Error := Check ("h0", H0, True);
      R : Real;
      function Finite (Name : String; X : Real) return Error
      is (if Is_Finite (X)
          then (Kind => Ok)
          else Invalid_Input_Error (Name, "must be finite"));
   begin
      if E.Kind = Ok then
         E := Check ("om0", Om0);
      end if;
      if E.Kind = Ok then
         case De.Kind is
            when Lambda     =>
               null;

            when Constant_W =>
               E := Finite ("w", De.W);

            when W0_Wa      =>
               E := Finite ("w0", De.W0);
               if E.Kind = Ok then
                  E := Finite ("wa", De.Wa);
               end if;
         end case;
      end if;
      if E.Kind = Ok then
         E := Check ("t_cmb0", Rad.T_Cmb0);
      end if;
      if E.Kind = Ok then
         E := Check ("n_eff", Rad.N_Eff);
      end if;
      if E.Kind /= Ok then
         return (False, E);
      end if;
      R := Rad.T_Cmb0 * Rad.T_Cmb0 / H0;
      C.Og := Real (Constants_64.Photon_Density_H2_Per_K4) * R * R;
      C.Onu :=
        Rad.N_Eff
        * Real (Constants_64.Neutrino_Density_Per_Photon_Density)
        * C.Og;
      if not Is_Finite (C.Og + C.Onu) then
         return
           (False,
            Invalid_Input_Error
              ("t_cmb0",
               "the radiation density is not a finite value of the type"));
      end if;
      C.H := H0;
      C.Om := Om0;
      C.Dark := De;
      if Flat then
         C.Ode := 1.0 - Om0 - (C.Og + C.Onu);
         if Is_Nan (C.Ode) or else C.Ode < 0.0 then
            return
              (False,
               Invalid_Input_Error
                 ("om0",
                  "flat model: om0 plus the radiation density"
                  & " must be at most 1"));
         end if;
      else
         E := Check ("ode0", Ode0);
         if E.Kind /= Ok then
            return (False, E);
         end if;
         C.Ode := Ode0;
         C.Ok := 1.0 - Om0 - Ode0 - (C.Og + C.Onu);
      end if;
      return (True, C);
   end Create;
   function Dark_Energy_Term (C : Cosmology; A : Real) return Real is
      A2 : constant Real := A * A;
   begin
      case C.Dark.Kind is
         when Lambda     =>
            return A2 * A2;

         when Constant_W =>
            return Powf (A, 1.0 - 3.0 * C.Dark.W);

         when W0_Wa      =>
            return
              Powf (A, 1.0 - 3.0 * (C.Dark.W0 + C.Dark.Wa))
              * Exp (-3.0 * C.Dark.Wa * (1.0 - A));
      end case;
   end Dark_Energy_Term;
   function Scaled_E2 (C : Cosmology; A : Real) return Real is
      P : constant Real := (C.Og + C.Onu) + A * (C.Om + A * C.Ok);
   begin
      return (if C.Ode = 0.0 then P else P + C.Ode * Dark_Energy_Term (C, A));
   end Scaled_E2;
   Xs : constant array (1 .. 4) of Long_Float :=
     [0.183_434_642_495_649_8,
      0.525_532_409_916_329,
      0.796_666_477_413_626_7,
      0.960_289_856_497_536_3];
   Ws : constant array (1 .. 4) of Long_Float :=
     [0.362_683_783_378_362,
      0.313_706_645_877_887_27,
      0.222_381_034_453_374_48,
      0.101_228_536_290_376_26];
   function Gl8
     (F : not null access function (X : Real) return Real; A, B : Real)
      return Real
   is
      Center : constant Real := 0.5 * (A + B);
      Half   : constant Real := 0.5 * (B - A);
      Sum    : Real := 0.0;
      D      : Real;
   begin
      for I in Xs'Range loop
         D := Half * Real (Xs (I));
         Sum := Sum + Real (Ws (I)) * (F (Center - D) + F (Center + D));
      end loop;
      return Sum * Half;
   end Gl8;
   function Integrate
     (F : not null access function (X : Real) return Real; Lo, Hi : Real)
      return Result
   is
      type Interval is record
         A, B, Whole : Real;
      end record;
      Stack                                                        :
        array (1 .. 31) of Interval;
      Len                                                          : Natural :=
        1;
      Count                                                        : Natural :=
        0;
      First, Total                                                 : Real :=
        0.0;
      Tol                                                          :
        constant Real :=
          (if Real'Machine_Mantissa = 53
           then Real (1.0 / 549_755_813_888.0)
           else Real (1.0 / 131_072.0));
      A, B, Whole, Mid, Left, Right, Halves, Err, Quarters, Ql, Qr : Real;
      Small                                                        : Boolean;
      Limit                                                        :
        constant Result :=
          (False,
           No_Convergence_Error
             ("the integration rule reached its bisection or interval limit"));
   begin
      if Lo = Hi then
         return (True, 0.0);
      end if;
      Stack (1) := (Lo, Hi, Gl8 (F, Lo, Hi));
      while Len > 0 loop
         if Count >= 250 then
            return Limit;
         end if;
         A := Stack (Len).A;
         B := Stack (Len).B;
         Whole := Stack (Len).Whole;
         Len := Len - 1;
         Mid := 0.5 * (A + B);
         Left := Gl8 (F, A, Mid);
         Right := Gl8 (F, Mid, B);
         Halves := Left + Right;
         if not Is_Finite (Halves) or else not Is_Finite (Whole) then
            return
              (False,
               No_Value_Error
                 ("the integrand is not finite inside the interval"));
         end if;
         if Count = 0 then
            First := abs Halves;
         end if;
         Count := Count + 1;
         Err := abs (Halves - Whole);
         Small :=
           Err <= Tol * abs Halves
           or else Err <= Real'Model_Epsilon * First * ((B - A) / (Hi - Lo));
         if Small and then Count = 1 then
            Ql := 0.5 * (A + Mid);
            Qr := 0.5 * (Mid + B);
            Quarters :=
              Gl8 (F, A, Ql)
              + Gl8 (F, Ql, Mid)
              + Gl8 (F, Mid, Qr)
              + Gl8 (F, Qr, B);
            Small := abs (Quarters - Halves) <= Tol * abs Halves;
         end if;
         if Small then
            Total := Total + Halves;
         else
            if Len + 2 > Stack'Length
              or else Count >= 250
              or else Mid <= A
              or else Mid >= B
            then
               return Limit;
            end if;
            Stack (Len + 1) := (Mid, B, Right);
            Stack (Len + 2) := (A, Mid, Left);
            Len := Len + 2;
         end if;
      end loop;
      return (True, Total);
   end Integrate;
end Ricemath_Cosmo.Model;
