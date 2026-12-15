with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader; use Fixture_Reader;
with Replay_Rules;
with Ricemath_Cosmo; use Ricemath_Cosmo;
with Ricemath_Cosmo.Model, Ricemath_Cosmo.Distance;
with Ricemath_Cosmo.Time, Ricemath_Cosmo.Inverse_Time, Ricemath_Cosmo.Scale;
procedure Time_Scale_Tests is
   generic
      type Real is digits <>;
      Suffix : String;
   procedure Replay;
   procedure Replay is
      package M is new Ricemath_Cosmo.Model (Real);
      package Tm is new Ricemath_Cosmo.Time (M);
      package S is new Ricemath_Cosmo.Scale (M);
      package Inv is new Ricemath_Cosmo.Inverse_Time (M);
      package D is new Ricemath_Cosmo.Distance (M); use M; use M.Types; use M.Ops;
      pragma Validity_Checks (Off);
      Models : constant Table := Read ("../tests/fixtures/models" & Suffix & ".tsv");
      Values : constant Table := Read ("../tests/fixtures/values" & Suffix & ".tsv");
      Inverses : constant Table := Read ("../tests/fixtures/inverse" & Suffix & ".tsv");
      type Counts is array (1 .. 8) of Natural; Rows, Errors : Counts := [others => 0]; Eps : constant Real := Real'Model_Epsilon;
      function Num (T : Table; I : Positive; F : String) return Long_Float is
         V : Long_Float; P : Boolean;
      begin
         if Field (T, I, F) = "-" then return 0.0; end if;
         Number (Field (T, I, F), V, P); return V; end Num;
      function Index (F : String) return Natural is
        (if F = "distance_modulus" then 1 elsif F = "proper_kpc_per_arcmin" then 2 elsif F = "comoving_kpc_per_arcmin" then 3
         elsif F = "redshift_at_lookback_time" then 4 elsif F = "redshift_at_age" then 5 elsif F = "lookback_time" then 6 elsif F = "age" then 7 elsif F = "hubble_time" then 8 else 0);
      function Call (N : Positive; C : Cosmology; X : Real) return Result is
        (case N is when 1 => S.Distance_Modulus (C, X), when 2 => S.Proper_Kpc_Per_Arcmin (C, X), when 3 => S.Comoving_Kpc_Per_Arcmin (C, X),
         when 4 => Inv.Redshift_At_Lookback_Time (C, X), when 5 => Inv.Redshift_At_Age (C, X), when 6 => Tm.Lookback_Time (C, X), when 7 => Tm.Age (C, X), when others => (True, Tm.Hubble_Time (C)));
      procedure Check (T : Table; C : Cosmology; Id : String; Inverse : Boolean) is
         N : Natural; Got : Result; Prev, Prev_Bound : Long_Float := 0.0; Seen : Boolean := False;
      begin
         for I in 1 .. Natural (T.Rows.Length) loop
            N := Index (Field (T, I, "function"));
            if N > 0 and then Field (T, I, "model") = Id then
               declare
                  Input : constant String := (if Inverse then "value" else "z"); Output : constant String := (if Inverse then "z" else "o");
                  At_Row : constant String := Field (T, I, "function") & " " & Id & " " & Field (T, I, Input) & Suffix;
                  Want : constant String := Field (T, I, Output); Bound : constant Long_Float := Num (T, I, "k") * Long_Float (Eps) * Num (T, I, "scale");
               begin
                  Rows (N) := Rows (N) + 1; Got := Call (N, C, Real (Num (T, I, Input)));
                  if Want = "-" then
                     Errors (N) := Errors (N) + 1; Assert (not Got.Ok and then Got.Err.Kind = No_Value, At_Row & " No_Value");
                  else
                     Assert (Got.Ok, At_Row & " unexpected error"); Assert (Replay_Rules.Within (abs (Long_Float (Got.Value) - Num (T, I, Output)), Bound), At_Row & " O");
                     if not Inverse and then Field (T, I, "x") /= "-" then
                        Assert (abs (Long_Float (Got.Value) - Num (T, I, "x")) <= Bound + abs (Num (T, I, "x") - Num (T, I, "o")), At_Row & " X");
                     end if;
                     if N = 1 and then Field (T, I, "mono") /= "-" then
                        if Seen then Assert ((if Field (T, I, "mono") = "up" then Prev - Long_Float (Got.Value) else Long_Float (Got.Value) - Prev) <= 2.0 * Long_Float'Max (Bound, Prev_Bound), At_Row & " monotonic"); end if;
                        Prev := Long_Float (Got.Value); Prev_Bound := Bound; Seen := True;
                     end if;
                  end if; end; end if; end loop;
      end Check;
      --  Given both fixture precisions, Check replays every target row.
      --  When evaluated, values meet row bounds and errors retain their kind.
      procedure Boundary_Tests is
         Eds : constant Cosmology := Create (70.0, 1.0, 0.0, (Kind => Lambda), Radiation_None, True).Value;
         Ds : constant Cosmology := Create (70.0, 0.0, 0.0, (Kind => Lambda), Radiation_None, True).Value;
         R : Result;
         Th : constant Real := Tm.Hubble_Time (Eds);
      begin
         R := Tm.Age (Eds, 0.0); Assert (R.Ok and then abs (R.Value - 2.0 / 3.0 * Th) <= 16.0 * Eps * Th, "EdS age");
         R := Tm.Age (Ds, 0.0); Assert (not R.Ok and then R.Err = No_Value_Error ("the age integral has no finite value"), "infinite age text");
         R := Tm.Lookback_Time (Ds, 3.0); Assert (R.Ok and then abs (R.Value - Th * Ln_1P (3.0)) <= 16.0 * Eps * R.Value, "de Sitter lookback");
         R := Inv.Redshift_At_Age (Ds, 1.0); Assert (not R.Ok and then R.Err = No_Value_Error ("the age integral has no finite value"), "forward error");
         R := Inv.Redshift_At_Age (Ds, -1.0); Assert (not R.Ok and then R.Err = Invalid_Input_Error ("value", "must be greater than 0"), "input before age domain");
         R := Tm.Age (Ds, -1.0); Assert (not R.Ok and then R.Err = Invalid_Input_Error ("z", "must be at least 0"), "redshift before age domain");
      end Boundary_Tests;
      procedure Properties (C : Cosmology; Round_Trips : Boolean) is
         type Reals is array (Positive range <>) of Real;
         Got, Proper, Comoving, Da, V, Back, Mu1, Mu2, D1, D2 : Result;
         Previous : Real; T0 : Result;
      begin
         for N in 1 .. 5 loop
            for Bad of Reals'[-1.0, Sqrt (-1.0), Ln (0.0), -Ln (0.0)] loop
               Got := Call (N, C, Bad);
               Assert (not Got.Ok and then Got.Err.Kind = Invalid_Input and then Got.Err.Name_Text (1 .. Got.Err.Name_Last) = (if N <= 3 then "z" else "value"), "invalid input");
            end loop;
         end loop;
         Got := Call (1, C, 0.0); Assert (not Got.Ok and then Got.Err.Kind = No_Value, "zero modulus");
         for N in 2 .. 4 loop Got := Call (N, C, 0.0); Assert (Got.Ok and then Got.Value = 0.0, "zero scale or lookback"); end loop;
         Got := Call (5, C, 0.0); Assert (not Got.Ok and then Got.Err.Kind = Invalid_Input and then Got.Err.Name_Text (1 .. Got.Err.Name_Last) = "value", "zero age input");
         for Z of Reals'[1.0e-8, 0.01, 1.0, 10.0, 1100.0] loop
            Proper := Call (2, C, Z);
            if Proper.Ok then
               Comoving := Call (3, C, Z); Da := D.Angular_Diameter_Distance (C, Z);
               Assert (Comoving.Ok and then Da.Ok, "scale domain");
               Assert (abs (Comoving.Value - (1.0 + Z) * Proper.Value) <= 8.0 * Eps * abs Comoving.Value, "scale relation");
               Assert (abs (Proper.Value - Da.Value * 1000.0 * Real (Constants_64.Arcminute_Rad)) <= 4.0 * Eps * abs Proper.Value, "proper units");
            end if;
         end loop;
         for Z of Reals'[0.01, 1.0] loop
            Mu1 := Call (1, C, Z); Mu2 := Call (1, C, (if Z = 0.01 then 1.0 else 10.0));
            if Mu1.Ok and then Mu2.Ok then
               D1 := D.Luminosity_Distance (C, Z); D2 := D.Luminosity_Distance (C, (if Z = 0.01 then 1.0 else 10.0));
               Assert (abs (Mu2.Value - Mu1.Value - 5.0 * Log10 (D2.Value / D1.Value)) <= 16.0 * Eps * 50.0, "modulus difference");
            end if;
         end loop;
         if not Round_Trips then return; end if;
         T0 := Tm.Age (C, 0.0); Got := Call (5, C, T0.Value); Assert (Got.Ok and then Got.Value = 0.0, "age today");
         for N in 4 .. 5 loop
            Got := Call (N, C, 2.0 * T0.Value); Assert (not Got.Ok and then Got.Err.Kind = No_Value, "above age today");
            Previous := 0.0;
            for Z of Reals'[1.0e-6, 0.3, 2.5, 50.0] loop
               V := (if N = 4 then Tm.Lookback_Time (C, Z) else Tm.Age (C, Z)); Got := Call (N, C, V.Value);
               Assert (Got.Ok and then Got.Value > Previous, "inverse monotonicity"); Previous := Got.Value;
               Back := (if N = 4 then Tm.Lookback_Time (C, Got.Value) else Tm.Age (C, Got.Value));
               Assert (Back.Ok and then abs (Back.Value - V.Value) <= 64.0 * Eps * V.Value, "time round trip");
            end loop;
         end loop;
      end Properties;
   begin
      Boundary_Tests;
      for J in 1 .. Natural (Models.Rows.Length) loop
         if Field (Models, J, "error") = "-" then
            declare
               De : Dark_Energy; Rad : constant Radiation := (Real (Num (Models, J, "t_cmb0")), Real (Num (Models, J, "n_eff")));
               C : Model_Result; Id : constant String := Field (Models, J, "id");
            begin
               if Field (Models, J, "de") = "w" then De := (Constant_W, Real (Num (Models, J, "w0")));
               elsif Field (Models, J, "de") = "w0wa" then De := (W0_Wa, Real (Num (Models, J, "w0")), Real (Num (Models, J, "wa"))); end if;
               C := Create (Real (Num (Models, J, "h0")), Real (Num (Models, J, "om0")), Real (Num (Models, J, "ode0")), De, Rad, Field (Models, J, "kind") = "flat");
               Assert (C.Ok, "fixture model"); Check (Values, C.Value, Id, False); Check (Inverses, C.Value, Id, True);
               Properties (C.Value, Id in "flat_lcdm_rad" | "open_lcdm" | "wcdm" | "w0wa");
            end;
         end if;
      end loop;
      Assert (Rows = Counts'[360, 360, 360, 63, 56, 360, 360, 24], "all fixture rows");
      Assert (Errors = Counts'[41, 17, 17, 7, 7, 10, 25, 0], "all error rows");
   end Replay;
   procedure F32 is new Replay (Float, "_f32");
   procedure F64 is new Replay (Long_Float, "");
begin
   F32; F64;
end Time_Scale_Tests;
