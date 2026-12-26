with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Cosmo;
with Ricemath_Cosmo.Float_Ops;
with Fixture_Reader;
with Replay_Rules;
with Density_Distance_Tests;
with Hubble_Inverse_Tests;
with Time_Scale_Tests;
with F4_Tests;
with Transverse_Tests;
with Spectrum_Tests;
with Volume_Tests;
with Halo_Tests;
with Sets_Tests;
with Settings_Tests;
with Doc_Tests;
with Measured_Tests;
with Uncertain_Reference_Tests;

procedure Run_Tests is
   type Test_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Test_Case);
   overriding function Name (T : Test_Case) return AUnit.Message_String;

   use AUnit.Assertions;
   use Ricemath_Cosmo;

   --  The Rust sources are the reference; the tests read them from the repository.
   function Rust_File (Name : String) return String is ("../src/" & Name);

   function Strip (S : String) return String is
      R : String (1 .. S'Length);
      N : Natural := 0;
   begin
      for Ch of S loop
         if Ch /= '_' then
            N := N + 1;
            R (N) := Ch;
         end if;
      end loop;
      return R (1 .. N);
   end Strip;

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      F : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, "../Cargo.toml");
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            L : constant String := Ada.Text_IO.Get_Line (F);
         begin
            if L'Length > 10 and then L (1 .. 10) = "version = " then
               Assert (L (12 .. L'Last - 1) = Version, "Version differs from Cargo.toml");
               Ada.Text_IO.Close (F);
               return;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
      Assert (False, "no version line");
   end Test_Version;

   procedure Test_Error_Text (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Message (Invalid_Input_Error ("z", "must be finite")) = "invalid input z: must be finite",
              "invalid input text");
      Assert (Message (No_Value_Error ("the result is not a finite value of the type"))
              = "no value: the result is not a finite value of the type", "no value text");
      Assert (Message (No_Convergence_Error ("iteration limit")) = "no convergence: iteration limit",
              "no convergence text");
   end Test_Error_Text;

   procedure Check_Constants (Float_Type : Boolean) is
      F     : Ada.Text_IO.File_Type;
      Count : Natural := 0;
      Prefix : constant String := "pub const ";
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Rust_File ("constants.rs"));
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            L : constant String := Ada.Text_IO.Get_Line (F);
            Colon : constant Natural := Ada.Strings.Fixed.Index (L, ": f64 = ");
         begin
            if L'Length > Prefix'Length and then L (1 .. Prefix'Length) = Prefix and then Colon > 0 then
               declare
                  Name : constant String := L (Prefix'Length + 1 .. Colon - 1);
                  Semi : constant Natural := Ada.Strings.Fixed.Index (L, ";");
                  Text : constant String := Strip (L (Colon + 8 .. Semi - 1));
                  Slash : constant Natural := Ada.Strings.Fixed.Index (Text, " / ");
                  --  A value is a decimal or one division of two decimals (an exact fraction).
                  Want : constant Long_Float :=
                    (if Slash > 0
                     then Long_Float'Value (Text (Text'First .. Slash - 1))
                          / Long_Float'Value (Text (Slash + 3 .. Text'Last))
                     else Long_Float'Value (Text));
                  Found : Boolean := False;
               begin
                  for E of Ricemath_Cosmo.Constants_64.Table loop
                     if Ada.Strings.Fixed.Trim (E.Name, Ada.Strings.Both) = Name then
                        Found := True;
                        Count := Count + 1;
                        if Float_Type then
                           Assert (Float (E.Value) = Float (Want), Name & " (Float)");
                        else
                           Assert (E.Value = Want, Name & " (Long_Float)");
                        end if;
                     end if;
                  end loop;
                  Assert (Found, "missing " & Name);
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
      Assert (Count = Ricemath_Cosmo.Constants_64.Table'Length, "constant count");
   end Check_Constants;

   procedure Test_Constants_Float (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ricemath_Cosmo.Instances.Float_Types;
   begin
      Check_Constants (True);
      Assert (Table_Value (1) = C (Ricemath_Cosmo.Constants_64.Table (1).Value),
              "table as Float");
   end Test_Constants_Float;

   procedure Test_Constants_Long (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ricemath_Cosmo.Instances.Long_Float_Types;
   begin
      Check_Constants (False);
      Assert (Table_Value (1) = C (Ricemath_Cosmo.Constants_64.Table (1).Value),
              "table as Long_Float");
   end Test_Constants_Long;

   --  Rows of the Go reader: lines that are not comments, less the column line.
   function Go_Rows (Path : String) return Natural is
      F : Ada.Text_IO.File_Type;
      N : Natural := 0;
   begin
      Ada.Text_IO.Open (F, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (F) loop
         declare
            L : constant String := Ada.Text_IO.Get_Line (F);
         begin
            if L'Length = 0 or else L (L'First) /= '#' then
               N := N + 1;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (F);
      return N - 1;
   end Go_Rows;

   procedure Test_Fixture_Rows (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      type Name_List is array (1 .. 7) of String (1 .. 15);
      Names : constant Name_List :=
        ["constants.tsv  ", "inverse.tsv    ", "inverse_f32.tsv", "models.tsv     ",
         "models_f32.tsv ", "values.tsv     ", "values_f32.tsv "];
   begin
      for Raw of Names loop
         declare
            N : constant String := Ada.Strings.Fixed.Trim (Raw, Ada.Strings.Both);
            Tab : constant Fixture_Reader.Table := Fixture_Reader.Read ("../tests/fixtures/" & N);
         begin
            Assert (Natural (Tab.Rows.Length) = Go_Rows ("../go/testdata/fixtures/" & N),
                    "row count of " & N);
         end;
      end loop;
   end Test_Fixture_Rows;

   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab_Char : constant Character := Character'Val (9);
      Tab_Rows : Fixture_Reader.Table;
   begin
      Tab_Rows := Fixture_Reader.Parse ("x", "# c" & ASCII.LF & "a" & Tab_Char & "b" & ASCII.LF
                                   & "1" & Tab_Char & "2" & ASCII.LF & "3" & ASCII.LF);
      Assert (Tab_Rows.Rows.Is_Empty, "no error");
   exception
      when E : Fixture_Reader.Fixture_Error =>
         Assert (Ada.Exceptions.Exception_Message (E) = "x: line 4: bad row ""3""",
                 Ada.Exceptions.Exception_Message (E));
   end Test_Bad_Row;

   procedure Test_Numbers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      pragma Validity_Checks (Off);
      V : Long_Float;
      P : Boolean;
   begin
      Fixture_Reader.Number ("nan", V, P);
      Assert (P and then V /= V, "nan");
      Fixture_Reader.Number ("-inf", V, P);
      Assert (P and then V < Long_Float'First, "-inf");
      Fixture_Reader.Number ("-", V, P);
      Assert (not P, "empty field");
      Fixture_Reader.Number ("1.5e-3", V, P);
      Assert (V = 1.5e-3, "decimal");
      Assert (Replay_Rules.Same_Bits (Long_Float'Copy_Sign (0.0, -1.0), -0.0), "-0");
      Assert (not Replay_Rules.Same_Bits (0.0, -0.0), "0 and -0 differ");
      Assert (Replay_Rules.Close (1.0, 1.0 + 1.0e-12, 1.0, 1.0e-12, 2.0), "close");
      Assert (not Replay_Rules.Close (1.0, 1.1, 1.0, 1.0e-12, 2.0), "far");
   end Test_Numbers;

   generic
      type Real is digits <>;
   procedure Check_Float_Helpers;
   procedure Check_Float_Helpers is
      package Ops is new Ricemath_Cosmo.Float_Ops (Real);
      use Ops;
      type Values is array (Positive range <>) of Real;
      --  Inputs and expected results from go/model_test.go, TestModelFloatHelpers.
      Actual : constant Values :=
        [Sqrt (4.0), Cbrt (8.0), Exp (0.0), Exp_M1 (0.0), Ln (1.0),
         Ln_1P (0.0), Log10 (100.0), Powf (2.0, 3.0), Sin (0.0), Cos (0.0),
         Sinh (0.0), Cosh (0.0), Asin (0.0), Asinh (0.0)];
      Want : constant Values :=
        [2.0, 2.0, 1.0, 0.0, 0.0, 0.0, 2.0, 8.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0];
   begin
      for I in Actual'Range loop
         Assert (Actual (I) = Want (I), "Go float helper" & I'Image);
      end loop;
      Assert (To_F64 (From_F64 (1.5)) = 1.5 and then Abs_Of (-2.0) = 2.0,
              "conversion and absolute value");
      Assert (Min (1.0, 2.0) = 1.0 and then Max (2.0, 1.0) = 2.0
              and then Is_Finite (0.0) and then not Is_Nan (0.0), "float predicates");
      Assert (Is_Nan (Sqrt (-1.0)) and then not Is_Finite (Ln (0.0)), "special values");
      Assert (Min (Sqrt (-1.0), 2.0) = 2.0 and then Max (2.0, Sqrt (-1.0)) = 2.0,
              "NaN operands");
      Assert (Exp_M1 (Real'Model_Epsilon / 4.0) = Real'Model_Epsilon / 4.0
              and then Ln_1P (Real'Model_Epsilon / 4.0) = Real'Model_Epsilon / 4.0,
              "small arguments retain precision");
   end Check_Float_Helpers;

   procedure Test_Float_Helpers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Check_Float is new Check_Float_Helpers (Float);
      procedure Check_Long is new Check_Float_Helpers (Long_Float);
   begin
      Check_Float;
      Check_Long;
   end Test_Float_Helpers;

   procedure Test_Density_Distance (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Density_Distance_Tests;

   end Test_Density_Distance;

   procedure Test_Hubble_Inverse (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Hubble_Inverse_Tests;
   end Test_Hubble_Inverse;
   procedure Test_F4 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      F4_Tests;
   end Test_F4;
   procedure Test_Time_Scale (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Time_Scale_Tests;
   end Test_Time_Scale;
   procedure Test_Transverse (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Transverse_Tests;
   end Test_Transverse;
   procedure Test_Volume (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Volume_Tests;
   end Test_Volume;
   procedure Test_Halo (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Halo_Tests;
   end Test_Halo;
   procedure Test_Sets (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Sets_Tests;
   end Test_Sets;
   procedure Test_Settings (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Settings_Tests;
   end Test_Settings;
   procedure Test_Spectrum (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Spectrum_Tests;
   end Test_Spectrum;
   procedure Test_Doc (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Doc_Tests;
   end Test_Doc;
   procedure Test_Measured (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Measured_Tests;
      Uncertain_Reference_Tests;
   end Test_Measured;
   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine
        (T, Test_Measured'Unrestricted_Access, "measured overloads and reference");
      Register_Routine (T, Test_Doc'Unrestricted_Access, "docs/ada.md equals example and functions");
      Register_Routine (T, Test_Volume'Unrestricted_Access, "volume replay");
      Register_Routine (T, Test_Halo'Unrestricted_Access, "halo replay");
      Register_Routine (T, Test_Sets'Unrestricted_Access, "named sets and observers");
      Register_Routine
        (T, Test_Settings'Unrestricted_Access, "settings and config text");
      Register_Routine
        (T, Test_Spectrum'Unrestricted_Access, "spectrum replay");
      Register_Routine (T, Test_Transverse'Unrestricted_Access, "transverse replay");
      Register_Routine (T, Test_Time_Scale'Unrestricted_Access, "time and scale replay");
      Register_Routine (T, Test_F4'Unrestricted_Access, "F4 dark-energy tails and f32 E");
      Register_Routine (T, Test_Hubble_Inverse'Unrestricted_Access, "Hubble and inverse replay");
      Register_Routine (T, Test_Density_Distance'Unrestricted_Access, "density and distance replay");
      Register_Routine (T, Test_Version'Unrestricted_Access, "Version equals Cargo.toml");
      Register_Routine (T, Test_Error_Text'Unrestricted_Access, "error texts equal Rust Display");
      Register_Routine (T, Test_Constants_Float'Unrestricted_Access, "constants, Float");
      Register_Routine (T, Test_Constants_Long'Unrestricted_Access, "constants, Long_Float");
      Register_Routine (T, Test_Fixture_Rows'Unrestricted_Access, "fixture row counts equal Go");
      Register_Routine (T, Test_Bad_Row'Unrestricted_Access, "bad row names the line");
      Register_Routine (T, Test_Float_Helpers'Unrestricted_Access, "float helpers equal Go");
      Register_Routine (T, Test_Numbers'Unrestricted_Access, "number fields and replay rules");
   end Register_Tests;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("ricemath_cosmo");
   end Name;
   The_Case : aliased Test_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (The_Case'Unrestricted_Access);
      return S;
   end Suite;

   procedure Runner is new AUnit.Run.Test_Runner (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Runner (Reporter);
end Run_Tests;
