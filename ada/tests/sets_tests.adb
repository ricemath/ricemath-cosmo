with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Cosmo;   use Ricemath_Cosmo;
with Ricemath_Cosmo.Model, Ricemath_Cosmo.Parameter_Sets;
with Ricemath_Cosmo.Volume, Ricemath_Cosmo.Scale;

--  Given the named sets and the observer functions, identities of the Rust
--  tests hold and invalid input gives the error kind of the Rust code.
procedure Sets_Tests is
   generic
      type Real is digits <>;
   procedure Check_All;
   procedure Check_All is
      package M is new Ricemath_Cosmo.Model (Real);
      package P is new Ricemath_Cosmo.Parameter_Sets (M);
      package V is new Ricemath_Cosmo.Volume (M);
      package S is new Ricemath_Cosmo.Scale (M);
      use M;
      use M.Types;
      Eps : constant Real := Real'Model_Epsilon;
      Set : P.Cosmology_Set;
      Err : Error;
      Rad : Radiation;
      Got : Boolean;
   begin
      for I in 1 .. P.Set_Count loop
         Err := P.Cosmology_Set_By_Key (P.Set_Key (I), Set);
         Assert (Err.Kind = Ok, "key " & P.Set_Key (I));
         if I < 4 then
            Assert
              (abs (Set.Om0.Value + Set.Ode0.Value - 1.0) <= 1.0001e-4,
               "om0 + ode0");
         end if;
         P.Set_Radiation (Set, Rad, Got);
         Assert (Got = (I < 4), "radiation");
         declare
            C : constant Model_Result := P.Cosmology_From_Set (Set, Rad);
         begin
            Assert
              (C.Ok and then Long_Float (H0 (C.Value)) = Long_Float (Real (Set.H0.Value)),
               "model");
         end;
      end loop;
      Err := P.Cosmology_Set_By_Key ("nope", Set);
      Assert (Err.Kind = Invalid_Input, "unknown key");
      Assert (abs (P.Ob0 (P.Wmap9_Ecmb_Bao_H0) - 0.02223 / (0.6932 * 0.6932)) < 1.0e-12, "ob0");
      Err := P.Cosmology_Set_By_Key ("planck2018_ttteee_lowe_lensing", Set);
      P.Set_Radiation (Set, Rad, Got);
      declare
         C   : constant Cosmology := P.Cosmology_From_Set (Set, Rad).Value;
         A   : constant Result := P.Proper_Kpc_Per_Arcsec (C, 1.0);
         B   : constant Result := S.Proper_Kpc_Per_Arcmin (C, 1.0);
         T1  : Result := P.Lookback_Time_Between (C, 1.0, 1.0);
         T2  : constant Result := P.Lookback_Time_Between (C, 0.0, 0.5);
         T3  : constant Result := P.Lookback_Time_Between (C, 0.5, 1.0);
         T4  : constant Result := P.Lookback_Time_Between (C, 0.0, 1.0);
         Full : constant Result := V.Comoving_Volume_Between (C, 0.5, 1.0);
         Pi  : constant Real := Real (3.141_592_653_589_793_238_462_643);
         Deg : constant Real := 180.0 / Pi;
         Sky : constant Real := 4.0 * Pi * Deg * Deg;
         Sv  : Result;
         L   : Result;
         F   : Result;
         Bl  : Result;
      begin
         Assert (A.Ok and then B.Ok and then abs (A.Value - B.Value / 60.0) <= 4.0 * Eps * A.Value, "arcsec");
         Assert (T1.Ok and then T1.Value = 0.0, "zero interval");
         Assert (T2.Ok and then T3.Ok and then T4.Ok and then abs (T2.Value + T3.Value - T4.Value) <= 1.0e3 * Eps * T4.Value, "additive");
         T1 := P.Lookback_Time_Between (C, 1.0, 0.5);
         Assert (not T1.Ok and then T1.Err.Kind = Invalid_Input, "z2 < z1");
         Sv := P.Survey_Comoving_Volume (C, 0.5, 1.0, Sky);
         Assert (Sv.Ok and then Full.Ok and then abs (Sv.Value - Full.Value) <= 1.0e3 * Eps * Full.Value, "whole sky");
         Sv := P.Survey_Comoving_Volume (C, 0.5, 1.0, 0.0);
         Assert (not Sv.Ok and then Sv.Err.Kind = Invalid_Input, "area 0");
         --  A luminosity is above the largest Float: f64 only, as in Rust.
         if Real'Digits < 10 then
            L := P.Luminosity_Erg_S (C, 0.5, 1.0e-13);
            Assert (not L.Ok and then L.Err.Kind = No_Value, "float range");
         else
            L := P.Luminosity_Erg_S (C, 0.5, 1.0e-13);
            Assert (L.Ok, "luminosity");
            F := P.Flux_Erg_S_Cm2 (C, 0.5, L.Value);
            Assert (F.Ok and then abs (F.Value - 1.0e-13) <= 1.0e3 * Eps * 1.0e-13, "round trip");
            Bl := P.Band_Luminosity_Erg_S (C, 0.5, 1.0e-13, 2.0);
            Assert (Bl.Ok and then Bl.Value = L.Value, "index 2");
         end if;
         Bl := P.Band_Luminosity_Erg_S (C, 0.5, -1.0, 2.0);
         Assert (not Bl.Ok and then Bl.Err.Kind = Invalid_Input, "flux -1");
         Bl := P.Band_Luminosity_Erg_S (C, 0.5, 1.0, M.Ops.Sqrt (-1.0));
         Assert (not Bl.Ok and then Bl.Err.Kind = Invalid_Input, "index inf");
      end;
   end Check_All;
   procedure F32 is new Check_All (Float);
   procedure F64 is new Check_All (Long_Float);
begin
   F32;
   F64;
end Sets_Tests;
