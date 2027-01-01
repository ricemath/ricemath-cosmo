with Ada.Strings.Fixed;
with Ricemath_Cosmo.Density;
with Ricemath_Cosmo.Distance;
with Ricemath_Cosmo.Scale;
with Ricemath_Cosmo.Time;

package body Ricemath_Cosmo.Settings_Calc
  with SPARK_Mode => Off
is
   use Ricemath_Cosmo.Config;
   use type S.Halo_Reference_Kind;

   package Dist is new Ricemath_Cosmo.Distance (M);
   package Tm is new Ricemath_Cosmo.Time (M);
   package Sc is new Ricemath_Cosmo.Scale (M);
   package Dn is new Ricemath_Cosmo.Density (M);

   function Dark (X : S.Cosmo_Settings) return Dark_Energy
   is (if X.Wa.Value /= 0.0
       then
         (Kind => W0_Wa,
          W0   => Real (X.W0.Value),
          Wa   => Real (X.Wa.Value))
       elsif X.W0.Value /= -1.0
       then (Kind => Constant_W, W => Real (X.W0.Value))
       else (Kind => Lambda));

   function Settings_Cosmology (X : S.Cosmo_Settings) return M.Model_Result is
      Rad   : Radiation := Radiation_None;
      Found : Boolean := True;
   begin
      if X.Include_Radiation then
         PS.Set_Radiation (X.Parameters, Rad, Found);
      end if;
      if not Found then
         return
           (Ok  => False,
            Err =>
              No_Value_Error
                ("the set has no t_cmb0 or n_eff: set them, or "
                 & "include_radiation: 0"));
      end if;
      return
        M.Create
          (Real (X.Parameters.H0.Value),
           Real (X.Parameters.Om0.Value),
           0.0,
           Dark (X),
           Rad,
           True);
   end Settings_Cosmology;

   function Failed (R : M.Model_Result) return Result
   is ((Ok => False, Err => R.Err));

   function Settings_Comoving_Distance
     (X : S.Cosmo_Settings; Z : Real) return Result
   is
      C : constant M.Model_Result := Settings_Cosmology (X);
   begin
      return
        (if C.Ok then Dist.Comoving_Distance (C.Value, Z) else Failed (C));
   end Settings_Comoving_Distance;

   function Settings_Luminosity_Distance
     (X : S.Cosmo_Settings; Z : Real) return Result
   is
      C : constant M.Model_Result := Settings_Cosmology (X);
   begin
      return
        (if C.Ok then Dist.Luminosity_Distance (C.Value, Z) else Failed (C));
   end Settings_Luminosity_Distance;

   function Settings_Angular_Diameter_Distance
     (X : S.Cosmo_Settings; Z : Real) return Result
   is
      C : constant M.Model_Result := Settings_Cosmology (X);
   begin
      return
        (if C.Ok
         then Dist.Angular_Diameter_Distance (C.Value, Z)
         else Failed (C));
   end Settings_Angular_Diameter_Distance;

   function Settings_Distance_Modulus
     (X : S.Cosmo_Settings; Z : Real) return Result
   is
      C : constant M.Model_Result := Settings_Cosmology (X);
   begin
      return (if C.Ok then Sc.Distance_Modulus (C.Value, Z) else Failed (C));
   end Settings_Distance_Modulus;

   function Settings_Lookback_Time
     (X : S.Cosmo_Settings; Z : Real) return Result
   is
      C : constant M.Model_Result := Settings_Cosmology (X);
   begin
      return (if C.Ok then Tm.Lookback_Time (C.Value, Z) else Failed (C));
   end Settings_Lookback_Time;

   function Settings_Age (X : S.Cosmo_Settings; Z : Real) return Result is
      C : constant M.Model_Result := Settings_Cosmology (X);
   begin
      return (if C.Ok then Tm.Age (C.Value, Z) else Failed (C));
   end Settings_Age;

   function Settings_Proper_Kpc_Per_Arcsec
     (X : S.Cosmo_Settings; Z : Real) return Result
   is
      C : constant M.Model_Result := Settings_Cosmology (X);
   begin
      return
        (if C.Ok then PS.Proper_Kpc_Per_Arcsec (C.Value, Z) else Failed (C));
   end Settings_Proper_Kpc_Per_Arcsec;

   function Settings_Luminosity_Erg_S
     (X : S.Cosmo_Settings; Z, Flux_Erg_S_Cm2 : Real) return Result
   is
      C : constant M.Model_Result := Settings_Cosmology (X);
   begin
      return
        (if C.Ok
         then PS.Luminosity_Erg_S (C.Value, Z, Flux_Erg_S_Cm2)
         else Failed (C));
   end Settings_Luminosity_Erg_S;

   --  The overdensity of the halo reference at Z.
   function Overdensity
     (X : S.Cosmo_Settings; C : Cosmology; Z : Real) return Result is
   begin
      case X.Halo_Reference is
         when S.Critical    =>
            return (Ok => True, Value => Real (X.Halo_Overdensity));

         when S.Mean        =>
            declare
               Om : constant Result := Dn.Omega_Matter (C, Z);
            begin
               return
                 (if Om.Ok
                  then
                    (Ok    => True,
                     Value => Real (X.Halo_Overdensity) * Om.Value)
                  else Om);
            end;

         when S.Virial_Bn98 =>
            return H.Virial_Overdensity_Bn98 (C, Z);
      end case;
   end Overdensity;

   function Settings_Halo_Radius_Kpc
     (X : S.Cosmo_Settings; Z, Mass_Msun : Real) return Result
   is
      C : constant M.Model_Result := Settings_Cosmology (X);
   begin
      if not C.Ok then
         return Failed (C);
      end if;
      declare
         D : constant Result := Overdensity (X, C.Value, Z);
      begin
         return
           (if D.Ok
            then H.Halo_Radius_Kpc (C.Value, Z, Mass_Msun, D.Value)
            else D);
      end;
   end Settings_Halo_Radius_Kpc;

   function Settings_Halo_Mass_Msun
     (X : S.Cosmo_Settings; Z, Radius_Kpc : Real) return Result
   is
      C : constant M.Model_Result := Settings_Cosmology (X);
   begin
      if not C.Ok then
         return Failed (C);
      end if;
      declare
         D : constant Result := Overdensity (X, C.Value, Z);
      begin
         return
           (if D.Ok
            then H.Halo_Mass_Msun (C.Value, Z, Radius_Kpc, D.Value)
            else D);
      end;
   end Settings_Halo_Mass_Msun;

   function Settings_Halo_Concentration
     (X : S.Cosmo_Settings; Mass_Msun, Z : Real) return Result
   is
      Def  : constant H.Halo_Definition := X.Concentration_Relation.Definition;
      Same : constant Boolean :=
        (case Def.Kind is
           when H.Critical    =>
             X.Halo_Reference = S.Critical
             and then Def.Multiple = X.Halo_Overdensity,
           when H.Mean        =>
             X.Halo_Reference = S.Mean
             and then Def.Multiple = X.Halo_Overdensity,
           when H.Virial_Bn98 => X.Halo_Reference = S.Virial_Bn98);
   begin
      if not Same then
         return
           (Ok  => False,
            Err =>
              Invalid_Input_Error
                ("concentration_relation",
                 "its definition differs from halo_overdensity and "
                 & "halo_reference"));
      end if;
      return
        H.Halo_Concentration
          (X.Concentration_Relation,
           Mass_Msun * Real (X.Parameters.H0.Value) / 100.0,
           Z);
   end Settings_Halo_Concentration;

   function Settings_Halo_Multiplicity
     (X : S.Cosmo_Settings; Sigma, Z : Real) return Result
   is (H.Halo_Multiplicity (X.Multiplicity_Function, Sigma, Z));

   procedure Settings_Set_With_Sd
     (X       : in out S.Cosmo_Settings;
      Key     : String;
      Value   : Long_Float;
      Std_Dev : Long_Float;
      Err     : out Config_Error)
   is
      Work : S.Cosmo_Settings := X;
   begin
      S.Set (Work, Key, Value, Err);
      if not Err.Ok then
         return;
      end if;
      S.Set (Work, Key & "_sd", Std_Dev, Err);
      if Err.Ok then
         X := Work;
      end if;
   end Settings_Set_With_Sd;

   function Settings_Info_Count return Natural
   is (Ricemath_Cosmo.Settings_Info.Key_Count);

   function Settings_Info (Index : Positive) return Key_Doc is
      T     : constant Ricemath_Cosmo.Settings_Info.Key_Text :=
        Ricemath_Cosmo.Settings_Info.Table (Index);
      D     : constant S.Cosmo_Settings := S.Default_Settings;
      Value : Long_Float;
      Err   : Config_Error;
      Out_D : Key_Doc :=
        (Text          => T,
         Has_Default   => False,
         Default_Value => 0.0,
         Default_Name  => [others => ' '],
         Name_Last     => 0);

      procedure Name (Item : String) is
         Trimmed : constant String :=
           Ada.Strings.Fixed.Trim (Item, Ada.Strings.Both);
      begin
         Out_D.Name_Last := Trimmed'Length;
         Out_D.Default_Name (1 .. Trimmed'Length) := Trimmed;
      end Name;
   begin
      if T.Key.all = "parameters" then
         Name (D.Parameters.Key);
      elsif T.Key.all = "halo_reference" then
         Name (S.Name (D.Halo_Reference));
      elsif T.Key.all = "concentration_relation" then
         Name (D.Concentration_Relation.Key);
      elsif T.Key.all = "multiplicity_function" then
         Name (D.Multiplicity_Function.Key);
      else
         S.Get (D, T.Key.all, Value, Err);
         Out_D.Has_Default := Err.Ok;
         if Err.Ok then
            Out_D.Default_Value := Value;
         end if;
      end if;
      return Out_D;
   end Settings_Info;
end Ricemath_Cosmo.Settings_Calc;
