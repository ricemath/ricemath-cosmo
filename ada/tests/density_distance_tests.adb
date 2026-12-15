with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader; use Fixture_Reader;
with Replay_Rules;
with Ricemath_Cosmo; use Ricemath_Cosmo;
with Ricemath_Cosmo.Model;
with Ricemath_Cosmo.Density;
with Ricemath_Cosmo.Distance;
procedure Density_Distance_Tests is
   generic
      type Real is digits <>;
      Suffix : String;
   procedure Replay;
   procedure Replay is
      package M is new Ricemath_Cosmo.Model (Real);
      package D is new Ricemath_Cosmo.Density (M);
      package R is new Ricemath_Cosmo.Distance (M);
      pragma Validity_Checks (Off);
      use M; use M.Types;
      Models : constant Table := Read ("../tests/fixtures/models" & Suffix & ".tsv");
      Values : constant Table := Read ("../tests/fixtures/values" & Suffix & ".tsv");
      type Model_Array is array (Positive range <>) of Model_Result;
      Cs : Model_Array (1 .. Natural (Models.Rows.Length));
      Eps : constant Long_Float := Long_Float (Real'Model_Epsilon);
      Count : Natural := 0;
      type History is record Y, Bound : Long_Float := 0.0; Seen : Boolean := False; end record;
      Last : array (1 .. 13, Cs'Range) of History;
      function Index (F : String) return Positive is
         Names : constant String := "omega_matter|omega_dark_energy|omega_photon|omega_neutrino|omega_curvature|critical_density|dark_energy_density_scale|dark_energy_w|comoving_distance|luminosity_distance|angular_diameter_distance|growth_factor|growth_rate|";
         N : Positive := 1; Start : Positive := 1;
      begin
         for K in Names'Range loop
            if Names (K) = '|' then
               if Names (Start .. K - 1) = F then return N; end if;
               N := N + 1; Start := K + 1;
            end if;
         end loop;
         raise Program_Error;
      end Index;
      function Num (T : Table; I : Positive; F : String) return Long_Float is
         V : Long_Float; P : Boolean;
      begin
         if Field (T, I, F) in "c" | "z" then return 0.0; end if;
         Number (Field (T, I, F), V, P);
         return V;
      end Num;
      function Call (F : String; C : Cosmology; Z : Real) return Result is
      begin
         if F = "omega_matter" then return D.Omega_Matter (C, Z);
         elsif F = "omega_dark_energy" then return D.Omega_Dark_Energy (C, Z);
         elsif F = "omega_photon" then return D.Omega_Photon (C, Z);
         elsif F = "omega_neutrino" then return D.Omega_Neutrino (C, Z);
         elsif F = "omega_curvature" then return D.Omega_Curvature (C, Z);
         elsif F = "critical_density" then return D.Critical_Density (C, Z);
         elsif F = "dark_energy_density_scale" then return D.Dark_Energy_Density_Scale (C, Z);
         elsif F = "dark_energy_w" then return D.Dark_Energy_W (C, Z);
         elsif F = "comoving_distance" then return R.Comoving_Distance (C, Z);
         elsif F = "luminosity_distance" then return R.Luminosity_Distance (C, Z);
         elsif F = "angular_diameter_distance" then return R.Angular_Diameter_Distance (C, Z);
         elsif F = "growth_factor" then return D.Growth_Factor (C, Z);
         else return D.Growth_Rate (C, Z); end if;
      end Call;
      procedure Build_Models is
      begin
      for I in Cs'Range loop
         declare
            De : Dark_Energy;
            Rad : constant Radiation := (Real (Num (Models, I, "t_cmb0")),
                                         Real (Num (Models, I, "n_eff")));
         begin
            if Field (Models, I, "de") = "w" then
               De := (Constant_W, Real (Num (Models, I, "w0")));
            elsif Field (Models, I, "de") = "w0wa" then
               De := (W0_Wa, Real (Num (Models, I, "w0")), Real (Num (Models, I, "wa")));
            end if;
            Cs (I) := Create (Real (Num (Models, I, "h0")), Real (Num (Models, I, "om0")),
                              Real (Num (Models, I, "ode0")), De, Rad,
                              Field (Models, I, "kind") = "flat");
            if Field (Models, I, "error") = "-" then
               Assert (Cs (I).Ok, "model " & Field (Models, I, "id"));
            else
               Assert (not Cs (I).Ok and then Cs (I).Err.Kind = Invalid_Input,
                       "constructor error kind");
               Assert (Cs (I).Err.Name_Text (1 .. Cs (I).Err.Name_Last) =
                         Field (Models, I, "error"), "constructor input name");
            end if;
         end;
      end loop;
      end Build_Models;
      procedure Check_Row (V : Table; I, J : Positive; Got : Result;
                           At_Row : String; O, Bound : Long_Float) is
         F : constant String := Field (V, I, "function");
         Z : constant Real := Real (Num (V, I, "z"));
         Prev : History renames Last (Index (F), J);
         Y : Long_Float;
      begin
         if Field (V, I, "o") = "c" or Field (V, I, "o") = "z" then
            Assert (not Got.Ok and then Got.Err.Kind = Invalid_Input, At_Row & " kind");
            Assert (Got.Err.Name_Text (1 .. Got.Err.Name_Last) = Field (V, I, "o"), At_Row & " input");
         elsif Field (V, I, "o") = "-" then
            Assert (not Got.Ok and then Got.Err.Kind = No_Value, At_Row & " error");
         else
            Assert (Got.Ok, At_Row & " unexpected error"); Y := Long_Float (Got.Value);
            Assert (Replay_Rules.Within (abs (Y - O), Bound), At_Row & " O");
            if Field (V, I, "x") /= "-" then
               declare X : constant Long_Float := Num (V, I, "x"); begin
                  Assert (abs (Y - X) <= Bound + abs (X - O), At_Row & " X");
               end;
            end if;
            if Field (V, I, "mono") /= "-" then
               if Prev.Seen then
                  Assert ((if Field (V, I, "mono") = "up" then Prev.Y - Y else Y - Prev.Y)
                          <= 2.0 * Long_Float'Max (Bound, Prev.Bound), At_Row & " monotonic");
               end if;
               Prev := (Y, Bound, True);
            end if;
            for K in Cs'Range loop
               if Field (Models, J, "twin") = Field (Models, K, "id") then
                  declare Twin : constant Result := Call (F, Cs (K).Value, Z); begin
                     if Twin.Ok then
                        Assert (abs (Y - Long_Float (Twin.Value)) <=
                          Num (Models, J, "twin_band") * Num (V, I, "scale") + 2.0 * Bound, At_Row & " twin");
                     end if;
                  end;
               end if;
            end loop;
            if F = "growth_factor" and Z = 0.0 then Assert (Got.Value = 1.0, "D(0)"); end if;
            if Field (V, I, "model") = "einstein_de_sitter" and Index (F) >= 12 then
               Assert (abs (Y - (if F = "growth_factor" then 1.0 / (1.0 + Long_Float (Z)) else 1.0))
                       <= 4.0 * Bound, "EdS growth");
            end if;
         end if;
      end Check_Row;
      procedure Check_Values (Values : Table; Growth : Boolean := False) is
      begin
      for I in 1 .. Natural (Values.Rows.Length) loop
         declare
            F : constant String := Field (Values, I, "function");
         begin
            if F = "omega_matter" or F = "omega_dark_energy" or F = "omega_photon"
              or F = "omega_neutrino" or F = "omega_curvature" or F = "critical_density"
              or F = "dark_energy_density_scale" or F = "dark_energy_w"
              or F = "comoving_distance" or F = "luminosity_distance"
              or F = "angular_diameter_distance" or Growth
            then
               for J in Cs'Range loop
                  if Field (Models, J, "id") = Field (Values, I, "model") then
                     declare
                        Got : constant Result := Call (F, Cs (J).Value, Real (Num (Values, I, "z")));
                        At_Row : constant String := F & " " & Field (Values, I, "model")
                          & " " & Field (Values, I, "z") & Suffix;
                        O : constant Long_Float := Num (Values, I, "o");
                        Bound : constant Long_Float := Num (Values, I, "k") * Eps * Num (Values, I, "scale");
                     begin
                        Count := Count + 1;
                        Check_Row (Values, I, J, Got, At_Row, O, Bound);
                     end;
                  end if;
               end loop;
            end if;
         end;
      end loop;
      end Check_Values;
   begin
      Build_Models;
      Check_Values (Values);
      Assert (Count = (if Suffix = "" then 3960 else 3951), "replay count");
      Check_Values (Read ("../tests/data/growth" & Suffix & ".tsv"), True);
   end Replay;
   procedure Double_Replay is new Replay (Long_Float, "");
   procedure Single_Replay is new Replay (Float, "_f32");
begin
   Double_Replay;
   Single_Replay;
end Density_Distance_Tests;
