with Ricemath_Cosmo.Distance;
with Ricemath_Cosmo.Scale;
with Ricemath_Cosmo.Time;
with Ricemath_Cosmo.Volume;

package body Ricemath_Cosmo.Parameter_Sets
  with SPARK_Mode => Off --  Floating point named sets and observer functions.
is
   package Ds is new Ricemath_Cosmo.Distance (M);
   package Sc is new Ricemath_Cosmo.Scale (M);
   package Tm is new Ricemath_Cosmo.Time (M);
   package Vl is new Ricemath_Cosmo.Volume (M);
   use M.Ops;

   Pi : constant Real := Real (3.141_592_653_589_793_238_462_643);

   function Same_Key (A : String; B : String) return Boolean is
      Last : Natural := A'Last;
   begin
      while Last >= A'First and then A (Last) = ' ' loop
         Last := Last - 1;
      end loop;
      return A (A'First .. Last) = B;
   end Same_Key;

   function Set_Of (I : Positive) return Cosmology_Set
   is (case I is
         when 1 => Planck2018_Tttee_Lowe_Lensing,
         when 2 => Planck2018_Tttee_Lowe_Lensing_Bao,
         when 3 => Planck2015_Tttee_Lowp_Lensing_Ext,
         when others => Wmap9_Ecmb_Bao_H0);

   function Set_Key (I : Positive) return String is
      K : constant String := Set_Of (I).Key;
      Last : Natural := K'Last;
   begin
      while K (Last) = ' ' loop
         Last := Last - 1;
      end loop;
      return K (K'First .. Last);
   end Set_Key;

   function Cosmology_Set_By_Key
     (Key : String; Item : out Cosmology_Set) return Error is
   begin
      for I in 1 .. Set_Count loop
         if Same_Key (Set_Of (I).Key, Key) then
            Item := Set_Of (I);
            return (Kind => Ok);
         end if;
      end loop;
      Item := Planck2018_Tttee_Lowe_Lensing;
      return Invalid_Input_Error ("key", "unknown cosmology set key");
   end Cosmology_Set_By_Key;

   function Ob0 (S : Cosmology_Set) return Long_Float is
      H : constant Long_Float := S.H0.Value / 100.0;
   begin
      return S.Ob_H2.Value / (H * H);
   end Ob0;

   procedure Set_Radiation
     (S : Cosmology_Set; Rad : out Radiation; Found : out Boolean) is
   begin
      Found := S.Has_T_Cmb0 and then S.Has_N_Eff;
      Rad :=
        (if Found
         then (T_Cmb0 => Real (S.T_Cmb0), N_Eff => Real (S.N_Eff))
         else Radiation_None);
   end Set_Radiation;

   function Cosmology_From_Set
     (S : Cosmology_Set; Rad : Radiation := Radiation_None)
      return Model_Result
   is (Create
         (Real (S.H0.Value),
          Real (S.Om0.Value),
          0.0,
          (Kind => Lambda),
          Rad,
          True));

   function Proper_Kpc_Per_Arcsec (C : Cosmology; Z : Real) return Result is
      R : constant Result := Sc.Proper_Kpc_Per_Arcmin (C, Z);
   begin
      if not R.Ok then
         return R;
      end if;
      return Value (R.Value / Real (60.0));
   end Proper_Kpc_Per_Arcsec;

   function Lookback_Time_Between
     (C : Cosmology; Z1, Z2 : Real) return Result
   is
      E : Error := Check ("z1", Z1);
      function F (X : Real) return Real is
         A : constant Real := Exp (-X);
         P : constant Real := Scaled_E2 (C, A);
      begin
         if P > 0.0 then
            return A * A / Sqrt (P);
         end if;
         return Sqrt (-1.0);
      end F;
   begin
      if E.Kind = Ok then
         E := Check ("z2", Z2);
      end if;
      if E.Kind /= Ok then
         return (False, E);
      elsif Z2 < Z1 then
         return (False, Invalid_Input_Error ("z2", "must be at least z1"));
      elsif Z1 = Z2 then
         return (True, 0.0);
      end if;
      declare
         Integral : constant Result :=
           Integrate (F'Access, Ln_1P (Z1), Ln_1P (Z2));
      begin
         if not Integral.Ok then
            return Integral;
         end if;
         return Value (Tm.Hubble_Time (C) * Integral.Value);
      end;
   end Lookback_Time_Between;

   function Survey_Comoving_Volume
     (C : Cosmology; Z1, Z2, Area_Deg2 : Real) return Result
   is
      Deg : constant Real := Real (180.0) / Pi;
      Sky : constant Real := Real (4.0) * Pi * Deg * Deg;
   begin
      if not (Area_Deg2 > 0.0 and then Area_Deg2 <= Sky) then
         return
           (False,
            Invalid_Input_Error
              ("area_deg2",
               "must be above 0 and at most the whole sky"));
      end if;
      declare
         Shell : constant Result := Vl.Comoving_Volume_Between (C, Z1, Z2);
      begin
         if not Shell.Ok then
            return Shell;
         end if;
         return Value (Shell.Value * (Area_Deg2 / Sky));
      end;
   end Survey_Comoving_Volume;

   function Distance_Cm (C : Cosmology; Z : Real) return Result is
      D : constant Result := Ds.Luminosity_Distance (C, Z);
   begin
      if not D.Ok then
         return D;
      end if;
      return
        Value (D.Value * Real (Constants_64.Megaparsec_M) * Real (100.0));
   end Distance_Cm;

   function Luminosity_Erg_S
     (C : Cosmology; Z, Flux_Erg_S_Cm2 : Real) return Result
   is
      E : constant Error := Check ("flux_erg_s_cm2", Flux_Erg_S_Cm2);
   begin
      if E.Kind /= Ok then
         return (False, E);
      end if;
      declare
         D : constant Result := Distance_Cm (C, Z);
      begin
         if not D.Ok then
            return D;
         end if;
         return Value (Real (4.0) * Pi * D.Value * D.Value * Flux_Erg_S_Cm2);
      end;
   end Luminosity_Erg_S;

   function Flux_Erg_S_Cm2
     (C : Cosmology; Z, Luminosity_Erg_S : Real) return Result
   is
      E : constant Error := Check ("luminosity_erg_s", Luminosity_Erg_S);
   begin
      if E.Kind /= Ok then
         return (False, E);
      end if;
      declare
         D : constant Result := Distance_Cm (C, Z);
      begin
         if not D.Ok then
            return D;
         end if;
         return
           Value
             (Luminosity_Erg_S / (Real (4.0) * Pi * D.Value * D.Value));
      end;
   end Flux_Erg_S_Cm2;

   function Band_Luminosity_Erg_S
     (C : Cosmology; Z, Flux_Erg_S_Cm2, Photon_Index : Real) return Result
   is
   begin
      if not Is_Finite (Photon_Index) then
         return
           (False, Invalid_Input_Error ("photon_index", "must be finite"));
      end if;
      declare
         L : constant Result := Luminosity_Erg_S (C, Z, Flux_Erg_S_Cm2);
      begin
         if not L.Ok then
            return L;
         end if;
         return Value (L.Value * Powf (1.0 + Z, Photon_Index - 2.0));
      end;
   end Band_Luminosity_Erg_S;
end Ricemath_Cosmo.Parameter_Sets;
