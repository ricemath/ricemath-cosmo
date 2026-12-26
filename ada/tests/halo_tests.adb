with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;   use Fixture_Reader;
with Ricemath_Cosmo;   use Ricemath_Cosmo;
with Ricemath_Cosmo.Model, Ricemath_Cosmo.Halo;

--  Given tests/data/halo.tsv (read in place), each halo function agrees with its
--  reference at the bound of the Rust test, and invalid input gives an error.
procedure Halo_Tests is
   generic
      type Real is digits <>;
      Kind : String;
   procedure Replay;
   procedure Replay is
      package M is new Ricemath_Cosmo.Model (Real);
      package H is new Ricemath_Cosmo.Halo (M);
      use M;
      use M.Types;
      pragma Validity_Checks (Off);
      Tab   : constant Table := Read ("../tests/data/halo.tsv");
      Eps   : constant Long_Float := Long_Float (Real'Model_Epsilon);
      --  Float math functions come from Ada: a stated slack of 2 for Float.
      Slack : constant Long_Float := (if Real'Digits < 10 then 2.0 else 1.0);
      Count : Natural := 0;
      function Num (I : Positive; F : String) return Long_Float is
         X : Long_Float;
         P : Boolean;
      begin
         Number (Field (Tab, I, F), X, P);
         return X;
      end Num;
      function Flat_Model (I : Positive) return Cosmology is
         R : constant Model_Result :=
           Create
             (Real (Num (I, "a1")),
              Real (Num (I, "a2")),
              1.0 - Real (Num (I, "a2")),
              (Kind => Lambda),
              Radiation_None,
              True);
      begin
         Assert (R.Ok, "model");
         return R.Value;
      end Flat_Model;
   begin
      for I in 1 .. Natural (Tab.Rows.Length) loop
         if Field (Tab, I, "type") = Kind then
            declare
               Name   : constant String := Field (Tab, I, "function");
               Key    : constant String := Field (Tab, I, "key");
               A1     : constant Real := Real (Num (I, "a1"));
               A2     : constant Real := Real (Num (I, "a2"));
               A3     : constant Real := Real (Num (I, "a3"));
               A4     : constant Real :=
                 (if Field (Tab, I, "a4") = "-" then 0.0 else Real (Num (I, "a4")));
               A5     : constant Real :=
                 (if Field (Tab, I, "a5") = "-" then 0.0 else Real (Num (I, "a5")));
               Oracle : constant Long_Float := Num (I, "value");
               Bound  : constant Long_Float :=
                 Num (I, "k") * Eps * abs Oracle * Slack;
               Got    : Result;
               Rel    : H.Concentration_Relation;
               Set    : H.Multiplicity_Set;
               Found  : Boolean;
            begin
               if Name = "virial_overdensity_bn98" then
                  Got := H.Virial_Overdensity_Bn98 (Flat_Model (I), A3);
               elsif Name = "halo_radius_kpc" then
                  Got := H.Halo_Radius_Kpc (Flat_Model (I), A3, A4, A5);
               elsif Name = "halo_mass_msun" then
                  Got := H.Halo_Mass_Msun (Flat_Model (I), A3, A4, A5);
               elsif Name = "nfw_density_msun_kpc3" then
                  Got := H.Nfw_Density_Msun_Kpc3 (A1, A2, A3, A4);
               elsif Name = "nfw_enclosed_mass_msun" then
                  Got := H.Nfw_Enclosed_Mass_Msun (A1, A2, A3, A4);
               elsif Name = "nfw_circular_velocity_km_s" then
                  Got := H.Nfw_Circular_Velocity_Km_S (A1, A2, A3, A4);
               elsif Name = "nfw_potential_km2_s2" then
                  Got := H.Nfw_Potential_Km2_S2 (A1, A2, A3, A4);
               elsif Name = "nfw_convert_concentration" then
                  Got := H.Nfw_Convert_Concentration (A1, A2, A3);
               elsif Name = "halo_concentration" then
                  H.Concentration_Relation_By_Key (Key, Rel, Found);
                  Assert (Found, "relation key " & Key);
                  Got := H.Halo_Concentration (Rel, A1, A2);
               elsif Name = "halo_multiplicity" then
                  H.Multiplicity_Set_By_Key (Key, Set, Found);
                  Assert (Found, "set key " & Key);
                  Got := H.Halo_Multiplicity (Set, A1, A2);
               else
                  Got := (True, 0.0);
               end if;
               if Name = "tinker_alpha" then
                  Assert
                    (abs (-H.Tinker2008_Table2_Delta200.Z_Exponents (3) - Oracle)
                     <= 1.0e-14 * Oracle,
                     "tinker alpha");
               else
                  Assert (Got.Ok, Name & " unexpected error in row" & I'Image);
                  Assert
                    (abs (Long_Float (Got.Value) - Oracle) <= Bound,
                     Name & " row" & I'Image);
               end if;
               Count := Count + 1;
            end;
         end if;
      end loop;
      Assert (Count >= 67, "rows of " & Kind);
   end Replay;

   --  Given invalid input, a halo function gives the error kind of the Rust code.
   generic
      type Real is digits <>;
   procedure Invalid;
   procedure Invalid is
      package M is new Ricemath_Cosmo.Model (Real);
      package H is new Ricemath_Cosmo.Halo (M);
      use M;
      use M.Types;
      C : constant Cosmology :=
        Create (70.0, 0.3, 0.7, (Kind => Lambda), Radiation_None, True).Value;
      W : constant Cosmology :=
        Create (70.0, 0.3, 0.7, (Constant_W, -0.9), Radiation_None, True)
          .Value;
      R : Result;
      Rel : H.Concentration_Relation;
      Found : Boolean;
   begin
      R := H.Virial_Overdensity_Bn98 (C, -1.0);
      Assert (not R.Ok and then R.Err.Kind = Invalid_Input, "z");
      R := H.Virial_Overdensity_Bn98 (W, 0.0);
      Assert (not R.Ok and then R.Err.Kind = No_Value, "w model");
      R := H.Halo_Radius_Kpc (C, 0.0, -1.0, 200.0);
      Assert (not R.Ok and then R.Err.Kind = Invalid_Input, "mass");
      R := H.Nfw_Enclosed_Mass_Msun (1.0e12, 200.0, 5.0, -1.0);
      Assert (not R.Ok and then R.Err.Kind = Invalid_Input, "r");
      R := H.Nfw_Enclosed_Mass_Msun (1.0e12, 200.0, 5.0, 0.0);
      Assert (R.Ok and then R.Value = 0.0, "r zero");
      H.Concentration_Relation_By_Key ("none", Rel, Found);
      Assert (not Found, "unknown key");
      R := H.Halo_Concentration (H.Duffy2008_200c_Full_Z0_2, 0.0, 0.0);
      Assert (not R.Ok and then R.Err.Kind = Invalid_Input, "mass 0");
   end Invalid;

   procedure F32 is new Replay (Float, "f32");
   procedure F64 is new Replay (Long_Float, "f64");
   procedure Bad32 is new Invalid (Float);
   procedure Bad64 is new Invalid (Long_Float);
begin
   F32;
   F64;
   Bad32;
   Bad64;
end Halo_Tests;
