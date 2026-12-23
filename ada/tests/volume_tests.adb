with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;   use Fixture_Reader;
with Replay_Rules;
with Ricemath_Cosmo;   use Ricemath_Cosmo;
with Ricemath_Cosmo.Model, Ricemath_Cosmo.Volume;

procedure Volume_Tests is
   generic
      type Real is digits <>;
      Suffix : String;
   procedure Replay;
   procedure Replay is
      package M is new Ricemath_Cosmo.Model (Real);
      package V is new Ricemath_Cosmo.Volume (M);
      use M;
      use M.Types;
      pragma Validity_Checks (Off);
      Models : constant Table :=
        Read ("../tests/fixtures/models" & Suffix & ".tsv");
      Values : constant Table :=
        Read ("../tests/fixtures/values" & Suffix & ".tsv");
      Eps    : constant Real := Real'Model_Epsilon;
      --  Float math functions come from Ada (owner decision D68): a stated slack of 2.
      Slack  : constant Long_Float := (if Real'Digits < 10 then 2.0 else 1.0);
      Rows   : array (1 .. 2) of Natural := [0, 0];
      type Reals is array (Positive range <>) of Real;
      function Num (Tab : Table; I : Positive; F : String) return Long_Float is
         X : Long_Float;
         P : Boolean;
      begin
         if Field (Tab, I, F) = "-" then
            return 0.0;
         end if;
         Number (Field (Tab, I, F), X, P);
         return X;
      end Num;
      function Index (F : String) return Natural
      is (if F = "comoving_volume"
          then 1
          elsif F = "differential_comoving_volume"
          then 2
          else 0);
      --  Given a fixture model, Check replays its rows of the two functions.
      --  When evaluated, values meet the row bound and errors keep their kind.
      procedure Check (C : Cosmology; Id : String) is
         N   : Natural;
         Got : Result;
      begin
         for I in 1 .. Natural (Values.Rows.Length) loop
            N := Index (Field (Values, I, "function"));
            if N > 0 and then Field (Values, I, "model") = Id then
               declare
                  At_Row : constant String :=
                    Field (Values, I, "function")
                    & " "
                    & Id
                    & " "
                    & Field (Values, I, "z")
                    & Suffix;
                  Z      : constant Real := Real (Num (Values, I, "z"));
                  Bound  : constant Long_Float :=
                    Num (Values, I, "k")
                    * Long_Float (Eps)
                    * Num (Values, I, "scale")
                    * Slack;
               begin
                  Rows (N) := Rows (N) + 1;
                  Got :=
                    (if N = 1
                     then V.Comoving_Volume (C, Z)
                     else V.Differential_Comoving_Volume (C, Z));
                  if Field (Values, I, "o") = "-" then
                     Assert
                       (not Got.Ok and then Got.Err.Kind = No_Value,
                        At_Row & " No_Value");
                  else
                     Assert (Got.Ok, At_Row & " unexpected error");
                     Assert
                       (Replay_Rules.Within
                          (abs (Long_Float (Got.Value) - Num (Values, I, "o")),
                           Bound),
                        At_Row & " O");
                  end if;
               end;
            end if;
         end loop;
      end Check;
      --  Given the Rust tests of volume.rs, the factor, order and shell are checked.
      procedure Unit_Tests is
         C : constant Cosmology :=
           Create (70.0, 0.1, 2.0, (Kind => Lambda), Radiation_None, False)
             .Value;
         G : Result := V.Volume_Factor (0.0);
         A : Result;
      begin
         Assert (G.Ok and then G.Value = 1.0, "origin");
         for S of Reals'[1.0e-8, -1.0e-8] loop
            G := V.Volume_Factor (S);
            Assert
              (G.Ok and then abs (G.Value - (1.0 + S / 20.0)) <= 4.0 * Eps,
               "small curvature");
         end loop;
         G := V.Volume_Factor (-40.0);
         Assert (not G.Ok and then G.Err.Kind = No_Value, "antipode");
         A := V.Comoving_Volume_Between (C, 1.0, -1.0);
         Assert
           (not A.Ok
            and then A.Err.Kind = Invalid_Input
            and then A.Err.Name_Text (2) = '2',
            "z2 name");
         A := V.Comoving_Volume_Between (C, -1.0, 0.0);
         Assert (not A.Ok and then A.Err.Name_Text (2) = '1', "z1 name");
         A := V.Comoving_Volume_Between (C, 0.0, 0.0);
         Assert (A.Ok and then A.Value = 0.0, "empty shell");
      end Unit_Tests;
      --  Given a model, volume between 0 and z2 equals the volume to z2 and shells add.
      procedure Properties (C : Cosmology) is
         A, B, W : Result;
      begin
         A := V.Comoving_Volume_Between (C, 0.0, 1.0);
         B := V.Comoving_Volume (C, 1.0);
         if A.Ok and then B.Ok then
            Assert
              (abs (A.Value - B.Value) <= 1.0e3 * Eps * B.Value, "from zero");
         end if;
         A := V.Comoving_Volume_Between (C, 0.0, 0.5);
         B := V.Comoving_Volume_Between (C, 0.5, 2.0);
         W := V.Comoving_Volume_Between (C, 0.0, 2.0);
         if A.Ok and then B.Ok and then W.Ok then
            Assert
              (abs (A.Value + B.Value - W.Value) <= 1.0e3 * Eps * W.Value,
               "additive");
         end if;
      end Properties;
   begin
      Unit_Tests;
      for J in 1 .. Natural (Models.Rows.Length) loop
         if Field (Models, J, "error") = "-" then
            declare
               De  : Dark_Energy;
               Rad : constant Radiation :=
                 (Real (Num (Models, J, "t_cmb0")),
                  Real (Num (Models, J, "n_eff")));
               C   : Model_Result;
               Id  : constant String := Field (Models, J, "id");
            begin
               if Field (Models, J, "de") = "w" then
                  De := (Constant_W, Real (Num (Models, J, "w0")));
               elsif Field (Models, J, "de") = "w0wa" then
                  De :=
                    (W0_Wa,
                     Real (Num (Models, J, "w0")),
                     Real (Num (Models, J, "wa")));
               end if;
               C :=
                 Create
                   (Real (Num (Models, J, "h0")),
                    Real (Num (Models, J, "om0")),
                    Real (Num (Models, J, "ode0")),
                    De,
                    Rad,
                    Field (Models, J, "kind") = "flat");
               Assert (C.Ok, "fixture model");
               Check (C.Value, Id);
               Properties (C.Value);
            end;
         end if;
      end loop;
      --  The f32 fixture file holds 359 rows of comoving_volume and 360 of the other function.
      Assert
        (Rows (1) = (if Suffix = "" then 360 else 359) and then Rows (2) = 360,
         "all fixture rows");
   end Replay;
   procedure F32 is new Replay (Float, "_f32");
   procedure F64 is new Replay (Long_Float, "");
begin
   F32;
   F64;
end Volume_Tests;
