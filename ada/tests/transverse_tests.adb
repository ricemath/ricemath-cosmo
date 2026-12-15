with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader; use Fixture_Reader;
with Replay_Rules;
with Ricemath_Cosmo; use Ricemath_Cosmo;
with Ricemath_Cosmo.Model, Ricemath_Cosmo.Distance, Ricemath_Cosmo.Transverse;
procedure Transverse_Tests is
   generic
      type Real is digits <>;
      Suffix : String;
   procedure Replay;
   procedure Replay is
      package M is new Ricemath_Cosmo.Model (Real);
      package T is new Ricemath_Cosmo.Transverse (M);
      package D is new Ricemath_Cosmo.Distance (M); use M; use M.Types; use M.Ops;
      pragma Validity_Checks (Off);
      Models : constant Table := Read ("../tests/fixtures/models" & Suffix & ".tsv");
      Values : constant Table := Read ("../tests/fixtures/values" & Suffix & ".tsv");
      Eps : constant Real := Real'Model_Epsilon;
      type Counts is array (1 .. 4) of Natural; Rows, Errors : Counts := [others => 0];
      function Num (Tab : Table; I : Positive; F : String) return Long_Float is
         V : Long_Float; P : Boolean;
      begin
         if Field (Tab, I, F) = "-" then return 0.0; end if;
         Number (Field (Tab, I, F), V, P); return V; end Num;
      function Index (F : String) return Natural is
        (if F = "hubble_distance" then 1 elsif F = "transverse_comoving_distance" then 2
         elsif F = "comoving_distance_between" then 3 elsif F = "angular_diameter_distance_between" then 4 else 0);
      function Call (N : Positive; C : Cosmology; Z1, Z2 : Real) return Result is
        (case N is when 1 => (True, T.Hubble_Distance (C)), when 2 => T.Transverse_Comoving_Distance (C, Z1),
         when 3 => T.Comoving_Distance_Between (C, Z1, Z2), when others => T.Angular_Diameter_Distance_Between (C, Z1, Z2));
      --  Given a fixture model, Check replays its rows of the four functions.
      --  When evaluated, values meet the row bound and errors keep their kind.
      procedure Check (C : Cosmology; Id : String) is
         N : Natural; Got : Result;
      begin
         for I in 1 .. Natural (Values.Rows.Length) loop
            N := Index (Field (Values, I, "function"));
            if N > 0 and then Field (Values, I, "model") = Id then
               declare
                  At_Row : constant String := Field (Values, I, "function") & " " & Id & " " & Field (Values, I, "z") & Suffix;
                  Bound : constant Long_Float := Num (Values, I, "k") * Long_Float (Eps) * Num (Values, I, "scale");
               begin
                  Rows (N) := Rows (N) + 1; Got := Call (N, C, Real (Num (Values, I, "z")), Real (Num (Values, I, "z2")));
                  if Field (Values, I, "o") = "-" then
                     Errors (N) := Errors (N) + 1; Assert (not Got.Ok and then Got.Err.Kind = No_Value, At_Row & " No_Value");
                  else
                     Assert (Got.Ok, At_Row & " unexpected error");
                     Assert (Replay_Rules.Within (abs (Long_Float (Got.Value) - Num (Values, I, "o")), Bound), At_Row & " O");
                  end if;
               end;
            end if;
         end loop;
      end Check;
      --  Given a cosmology with a bounce, the between functions name z1 then z2 and accept empty intervals.
      procedure Order_Tests is
         C : constant Cosmology := Create (70.0, 0.1, 2.0, (Kind => Lambda), Radiation_None, False).Value;
         Inf : constant Real := Real'Last * 2.0;
         Zs : constant array (1 .. 5, 1 .. 2) of Real := [[Inf, 0.0], [-Inf, 1.0], [Sqrt (-1.0), -1.0], [1.0, -1.0], [1.0, -Inf]];
         Names : constant array (1 .. 5) of Character := "11122";
         type Reals is array (Positive range <>) of Real;
         R : Result;
      begin
         for N in 3 .. 4 loop
            for J in Zs'Range (1) loop
               R := Call (N, C, Zs (J, 1), Zs (J, 2));
               Assert (not R.Ok and then R.Err.Kind = Invalid_Input and then R.Err.Name_Text (2) = Names (J), "input order");
            end loop;
            for Z of Reals'[0.0, 1.0, 1100.0] loop
               R := Call (N, C, Z, Z); Assert (R.Ok and then R.Value = 0.0, "empty interval");
            end loop;
         end loop;
      end Order_Tests;
      --  Given each model, D_M(0,z) = D_C(z) and D_C12 adds over intervals.
      procedure Properties (C : Cosmology) is
         A, B, W : Result;
      begin
         A := T.Comoving_Distance_Between (C, 0.0, 1.0); B := D.Comoving_Distance (C, 1.0);
         if B.Ok then Assert (A.Ok and then A.Value = B.Value, "from zero"); end if;
         A := T.Comoving_Distance_Between (C, 0.0, 0.5); B := T.Comoving_Distance_Between (C, 0.5, 2.0);
         W := T.Comoving_Distance_Between (C, 0.0, 2.0);
         if A.Ok and then B.Ok and then W.Ok then Assert (abs (A.Value + B.Value - W.Value) <= 64.0 * Eps * W.Value, "additive"); end if;
      end Properties;
   begin
      Order_Tests;
      for J in 1 .. Natural (Models.Rows.Length) loop
         if Field (Models, J, "error") = "-" then
            declare
               De : Dark_Energy; Rad : constant Radiation := (Real (Num (Models, J, "t_cmb0")), Real (Num (Models, J, "n_eff")));
               C : Model_Result; Id : constant String := Field (Models, J, "id");
            begin
               if Field (Models, J, "de") = "w" then De := (Constant_W, Real (Num (Models, J, "w0")));
               elsif Field (Models, J, "de") = "w0wa" then De := (W0_Wa, Real (Num (Models, J, "w0")), Real (Num (Models, J, "wa"))); end if;
               C := Create (Real (Num (Models, J, "h0")), Real (Num (Models, J, "om0")), Real (Num (Models, J, "ode0")), De, Rad, Field (Models, J, "kind") = "flat");
               Assert (C.Ok, "fixture model"); Check (C.Value, Id); Properties (C.Value);
            end;
         end if;
      end loop;
      Assert (Rows (1) = 24 and then Rows (2) = 360 and then Rows (3) = 216 and then Rows (4) = 216, "all fixture rows");
   end Replay;
   procedure F32 is new Replay (Float, "_f32");
   procedure F64 is new Replay (Long_Float, "");
begin
   F32; F64;
end Transverse_Tests;
