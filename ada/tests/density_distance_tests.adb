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
      use M; use M.Types;
      Models : constant Table := Read ("../tests/fixtures/models" & Suffix & ".tsv");
      Values : constant Table := Read ("../tests/fixtures/values" & Suffix & ".tsv");
      type Model_Array is array (Positive range <>) of Model_Result;
      Cs : Model_Array (1 .. Natural (Models.Rows.Length));
      Eps : constant Long_Float := Long_Float (Real'Model_Epsilon);
      Count : Natural := 0;
      function Num (T : Table; I : Positive; F : String) return Long_Float is
         V : Long_Float; P : Boolean;
      begin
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
         else return R.Angular_Diameter_Distance (C, Z); end if;
      end Call;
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
      for I in 1 .. Natural (Values.Rows.Length) loop
         declare
            F : constant String := Field (Values, I, "function");
         begin
            if F = "omega_matter" or F = "omega_dark_energy" or F = "omega_photon"
              or F = "omega_neutrino" or F = "omega_curvature" or F = "critical_density"
              or F = "dark_energy_density_scale" or F = "dark_energy_w"
              or F = "comoving_distance" or F = "luminosity_distance"
              or F = "angular_diameter_distance"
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
                        if Field (Values, I, "o") = "-" then
                           Assert (not Got.Ok and then Got.Err.Kind = No_Value, At_Row & " error");
                        else
                           Assert (Got.Ok, At_Row & " unexpected error");
                           Assert (Replay_Rules.Within (abs (Long_Float (Got.Value) - O), Bound), At_Row & " O");
                           if Field (Values, I, "x") /= "-" then
                              declare X : constant Long_Float := Num (Values, I, "x"); begin
                                 Assert (abs (Long_Float (Got.Value) - X) <= Bound + abs (X - O), At_Row & " X");
                              end;
                           end if;
                        end if;
                     end;
                  end if;
               end loop;
            end if;
         end;
      end loop;
      Assert (Count = (if Suffix = "" then 3960 else 3951), "replay count");
   end Replay;
   procedure Double_Replay is new Replay (Long_Float, "");
   procedure Single_Replay is new Replay (Float, "_f32");
begin
   Double_Replay;
   Single_Replay;
end Density_Distance_Tests;
