with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader; use Fixture_Reader;
with Replay_Rules;
with Ricemath_Cosmo; use Ricemath_Cosmo;
with Ricemath_Cosmo.Model, Ricemath_Cosmo.Distance;
with Ricemath_Cosmo.Hubble, Ricemath_Cosmo.Inverse;
procedure Hubble_Inverse_Tests is
   generic
      type Real is digits <>;
      Suffix : String;
   procedure Replay;
   procedure Replay is
      package M is new Ricemath_Cosmo.Model (Real);
      package H is new Ricemath_Cosmo.Hubble (M);
      package Inv is new Ricemath_Cosmo.Inverse (M);
      package D is new Ricemath_Cosmo.Distance (M); use M; use M.Types; use M.Ops;
      pragma Validity_Checks (Off);
      Models : constant Table := Read ("../tests/fixtures/models" & Suffix & ".tsv");
      Values : constant Table := Read ("../tests/fixtures/values" & Suffix & ".tsv");
      Inverses : constant Table := Read ("../tests/fixtures/inverse" & Suffix & ".tsv");
      type Counts is array (1 .. 6) of Natural; Rows, Errors : Counts := [others => 0]; Eps : constant Real := Real'Model_Epsilon;
      function Num (T : Table; I : Positive; F : String) return Long_Float is
         V : Long_Float; P : Boolean;
      begin Number (Field (T, I, F), V, P); return V; end Num;
      function Index (F : String) return Natural is
        (if F = "e_function" then 1 elsif F = "inv_e_function" then 2 elsif F = "hubble_parameter" then 3
         elsif F = "redshift_at_comoving_distance" then 4 elsif F = "redshift_at_luminosity_distance" then 5 elsif F = "redshift_at_distance_modulus" then 6 else 0);
      function Call (N : Positive; C : Cosmology; X : Real) return Result is
      begin
         case N is
            when 1 => return H.E_Function (C, X); when 2 => return H.Inv_E_Function (C, X);
            when 3 => return H.Hubble_Parameter (C, X); when 4 => return Inv.Redshift_At_Comoving_Distance (C, X);
            when 5 => return Inv.Redshift_At_Luminosity_Distance (C, X); when others => return Inv.Redshift_At_Distance_Modulus (C, X);
         end case;
      end Call;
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
                  end if;
               end; end if; end loop;
      end Check;
      type Real_Array is array (Positive range <>) of Real;
      procedure Solver_Tests is
         Calls, Mode : Natural := 0; R : Result;
         Eds : constant Model_Result := Create (70.0, 1.0, 0.0, (Kind => Lambda), Radiation_None, True);
         function F (Z : Real) return Result is begin
            Calls := Calls + 1; Assert (Calls <= 220, "solver progress");
            case Mode is
               when 0 => return (True, Z * Z + Z); when 1 => return (True, Z + 3.0);
               when 2 => return (True, Z); when 3 => return (True, Z / (1.0 + Z));
               when others => return (False, No_Convergence_Error ("test")); end case;
         end F;
      begin
         R := H.E_Function (Eds.Value, 3.0); Assert (R.Ok and then R.Value = 8.0, "exact E");
         R := H.E_Function (Eds.Value, Real'Last / 2.0); Assert (not R.Ok and then R.Err.Kind = No_Value, "Hubble overflow");
         R := H.Inv_E_Function (Eds.Value, Real'Last / 2.0); Assert (R.Ok and then R.Value = 0.0, "inverse underflow");
         R := Inv.Solve_Rising (F'Access, 6.0); Assert (R.Ok and then abs (R.Value - 2.0) <= 8.0 * Eps, "polynomial root");
         Mode := 1; Calls := 0; R := Inv.Solve_Rising (F'Access, 3.0); Assert (R.Ok and then R.Value = 0.0, "zero boundary");
         R := Inv.Solve_Rising (F'Access, 2.0); Assert (not R.Ok and then R.Err.Kind = No_Value, "below boundary");
         Mode := 2; Calls := 0; R := Inv.Solve_Rising (F'Access, 1.0); Assert (R.Value = 1.0 and then Calls = 2, "exact endpoint");
         for Target of Real_Array'[Real (Long_Float'(1.0e12)), Real (Long_Float'(2.0e12))] loop
            Calls := 0; R := Inv.Solve_Rising (F'Access, Target); Assert (Calls = 22, "bracket work");
            Assert ((if Target = Real (Long_Float'(1.0e12)) then R.Ok and then R.Value = Target else not R.Ok and then R.Err.Kind = No_Value), "search cap"); end loop;
         Mode := 3; Calls := 0; R := Inv.Solve_Rising (F'Access, 2.0); Assert (not R.Ok and then R.Err.Kind = No_Value, "bounded function");
         Mode := 4; Calls := 0; R := Inv.Solve_Rising (F'Access, 10.0); Assert (not R.Ok and then R.Err = No_Convergence_Error ("test"), "callback error");
      end Solver_Tests;
      procedure Properties (C : Cosmology; Round_Trips : Boolean) is
         type Reals is array (Positive range <>) of Real;
         Bads : constant Reals := [-1.0, Sqrt (-1.0), Ln (0.0), -Ln (0.0)];
         E, I, Hh, Got, V, Back : Result;
      begin
         E := H.E_Function (C, 0.0); Hh := H.Hubble_Parameter (C, 0.0);
         Assert (abs (E.Value - 1.0) <= 8.0 * Eps and then abs (Hh.Value - H0 (C)) <= 8.0 * Eps * H0 (C), "today");
         for N in 1 .. 6 loop
            for Bad of Bads loop
               if N /= 6 or else Bad /= -1.0 then
                  Got := Call (N, C, Bad);
                  Assert (not Got.Ok and then Got.Err.Kind = Invalid_Input and then Got.Err.Name_Text (1 .. Got.Err.Name_Last) = (if N <= 3 then "z" else "value"), "invalid input");
               end if;
            end loop;
         end loop;
         for Z of Reals'[1.0e-8, 0.01, 0.3, 1.0, 5.0, 100.0, 1100.0, 1.0e6] loop
            E := H.E_Function (C, Z); I := H.Inv_E_Function (C, Z);
            if E.Ok and then I.Ok then
               Hh := H.Hubble_Parameter (C, Z);
               Assert (abs (E.Value * I.Value - 1.0) <= 4.0 * Eps and then abs (Hh.Value - H0 (C) * E.Value) <= 2.0 * Eps * Hh.Value, "Hubble identities");
            end if;
         end loop;
         Got := Inv.Redshift_At_Distance_Modulus (C, Real'Last);
         Assert (not Got.Ok and then Got.Err.Kind = No_Value, "modulus overflow");
         if not Round_Trips then return; end if;
         for Z of Reals'[1.0e-6, 0.3, 2.5, 50.0] loop
            for N in 4 .. 6 loop
               V := (if N = 4 then D.Comoving_Distance (C, Z) else D.Luminosity_Distance (C, Z));
               if V.Ok then
                  Got := Call (N, C, (if N = 6 then 5.0 * Log10 (V.Value) + 25.0 else V.Value));
                  Assert (Got.Ok, "round trip inverse");
                  if Got.Ok then
                     Back := (if N = 4 then D.Comoving_Distance (C, Got.Value) else D.Luminosity_Distance (C, Got.Value));
                     Assert ((if N = 6 then abs (Got.Value - Z) <= Real'Max (Real (Long_Float'(1.0e-11)), 128.0 * Eps) * Z else abs (Back.Value - V.Value) <= 64.0 * Eps * V.Value), "round trip");
                  end if;
               end if;
            end loop;
         end loop;
      end Properties;
   begin
      Solver_Tests;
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
            end; end if; end loop;
      Assert (Rows = Counts'[360, 360, 360, 63, 56, 49], "all fixture rows");
      Assert (Errors = Counts'[5, 5, 5, 7, 0, 0], "all error rows");
   end Replay;
   procedure F32 is new Replay (Float, "_f32");
   procedure F64 is new Replay (Long_Float, "");
begin
   F32; F64;
end Hubble_Inverse_Tests;
