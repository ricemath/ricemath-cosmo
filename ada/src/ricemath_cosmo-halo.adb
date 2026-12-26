with Ricemath_Cosmo.Density;
with Ricemath_Cosmo.Hubble;

package body Ricemath_Cosmo.Halo
  with SPARK_Mode => Off --  Floating point halo formulas and named relations.
is
   package Dn is new Ricemath_Cosmo.Density (M);
   package Hb is new Ricemath_Cosmo.Hubble (M);
   use M.Ops;

   function F (V : Long_Float) return Real renames From_F64;

   Solar_Mass_Parameter_M3_S2 : constant Long_Float := 1.327_124_4e20;
   Pi_64                      : constant Long_Float :=
     3.141_592_653_589_793_238_462_643;

   --  The two constants are computed in the order of the Rust code.
   function Radius_Constant return Real
   is (From_F64
         (2.0e3 * Solar_Mass_Parameter_M3_S2 / Constants_64.Megaparsec_M));
   function G_Kpc_Km2_S2_Per_Msun return Real
   is (From_F64
         (Solar_Mass_Parameter_M3_S2 / (Constants_64.Megaparsec_M * 1.0e3)));

   Pi : constant Real := Real (Pi_64);

   function Nfw_M (X : Real) return Real is
   begin
      if X < F (0.1) then
         declare
            Term : Real := X * X;
            Sum  : Real := 0.0;
            Sign : Real := 1.0;
            K    : Long_Float := 2.0;
         begin
            while K < 30.0 loop
               Sum := Sum + Sign * (F ((K - 1.0) / K) * Term);
               Term := Term * X;
               Sign := -Sign;
               K := K + 1.0;
            end loop;
            return Sum;
         end;
      end if;
      return Ln_1P (X) - X / (1.0 + X);
   end Nfw_M;

   function Fail (E : Error) return Result is (False, E);

   function Finite_Result (V : Real) return Result
   is (if Is_Finite (V)
       then (True, V)
       else
         (False,
          No_Value_Error
            ("the result is not finite or is above the largest value")));

   function Check_Halo (Mass, Radius, Conc : Real) return Error is
      E : Error := Check ("mass_msun", Mass, True);
   begin
      if E.Kind /= Ok then
         return E;
      end if;
      E := Check ("radius_kpc", Radius, True);
      if E.Kind /= Ok then
         return E;
      end if;
      return Check ("concentration", Conc, True);
   end Check_Halo;

   function Virial_Overdensity_Bn98 (C : Cosmology; Z : Real) return Result is
   begin
      if Ok0 (C) /= 0.0 or else De (C).Kind /= Lambda then
         return
           (False,
            No_Value_Error
              ("the fit is for a flat model with a cosmological constant"));
      end if;
      declare
         Om : constant Result := Dn.Omega_Matter (C, Z);
      begin
         if not Om.Ok then
            return Om;
         end if;
         declare
            X   : constant Real := Om.Value - 1.0;
            Pi2 : constant Real := Pi * Pi;
         begin
            return
              (True, F (18.0) * Pi2 + F (82.0) * X - F (39.0) * (X * X));
         end;
      end;
   end Virial_Overdensity_Bn98;


   function Halo_Radius_Kpc
     (C : Cosmology; Z, Mass_Msun, Overdensity : Real) return Result
   is
      E : Error := Check ("mass_msun", Mass_Msun, True);
   begin
      if E.Kind = Ok then
         E := Check ("overdensity", Overdensity, True);
      end if;
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      declare
         H : constant Result := Hb.Hubble_Parameter (C, Z);
      begin
         if not H.Ok then
            return H;
         end if;
         return
           Finite_Result
             (Cbrt
                (Radius_Constant
                 * (Mass_Msun / (Overdensity * (H.Value * H.Value)))));
      end;
   end Halo_Radius_Kpc;

   function Halo_Mass_Msun
     (C : Cosmology; Z, Radius_Kpc, Overdensity : Real) return Result
   is
      E : Error := Check ("radius_kpc", Radius_Kpc, True);
   begin
      if E.Kind = Ok then
         E := Check ("overdensity", Overdensity, True);
      end if;
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      declare
         H  : constant Result := Hb.Hubble_Parameter (C, Z);
         R3 : constant Real := Radius_Kpc * Radius_Kpc * Radius_Kpc;
      begin
         if not H.Ok then
            return H;
         end if;
         return
           Finite_Result
             ((R3 * Overdensity) * (H.Value * H.Value) / Radius_Constant);
      end;
   end Halo_Mass_Msun;

   function Nfw_Density_Msun_Kpc3
     (Mass_Msun, Radius_Kpc, Concentration, R_Kpc : Real) return Result
   is
      E : Error := Check_Halo (Mass_Msun, Radius_Kpc, Concentration);
   begin
      if E.Kind = Ok then
         E := Check ("r_kpc", R_Kpc, True);
      end if;
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      declare
         Rs    : constant Real := Radius_Kpc / Concentration;
         Y     : constant Real := R_Kpc / Rs;
         Norm  : constant Real :=
           F (4.0) * Pi * (Rs * Rs * Rs) * Nfw_M (Concentration);
         Shape : constant Real := Y * ((1.0 + Y) * (1.0 + Y));
      begin
         return Finite_Result (Mass_Msun / Norm / Shape);
      end;
   end Nfw_Density_Msun_Kpc3;

   function Nfw_Enclosed_Mass_Msun
     (Mass_Msun, Radius_Kpc, Concentration, R_Kpc : Real) return Result
   is
      E : Error := Check_Halo (Mass_Msun, Radius_Kpc, Concentration);
   begin
      if E.Kind = Ok then
         E := Check ("r_kpc", R_Kpc, False);
      end if;
      if E.Kind /= Ok then
         return Fail (E);
      elsif R_Kpc = 0.0 then
         return (True, 0.0);
      end if;
      declare
         Y : constant Real := R_Kpc * Concentration / Radius_Kpc;
      begin
         return
           Finite_Result (Mass_Msun * (Nfw_M (Y) / Nfw_M (Concentration)));
      end;
   end Nfw_Enclosed_Mass_Msun;

   function Nfw_Circular_Velocity_Km_S
     (Mass_Msun, Radius_Kpc, Concentration, R_Kpc : Real) return Result
   is
      M_In : constant Result :=
        Nfw_Enclosed_Mass_Msun (Mass_Msun, Radius_Kpc, Concentration, R_Kpc);
   begin
      if not M_In.Ok then
         return M_In;
      elsif R_Kpc = 0.0 then
         return (True, 0.0);
      end if;
      return
        Finite_Result (Sqrt (G_Kpc_Km2_S2_Per_Msun * (M_In.Value / R_Kpc)));
   end Nfw_Circular_Velocity_Km_S;

   function Nfw_Potential_Km2_S2
     (Mass_Msun, Radius_Kpc, Concentration, R_Kpc : Real) return Result
   is
      E : Error := Check_Halo (Mass_Msun, Radius_Kpc, Concentration);
   begin
      if E.Kind = Ok then
         E := Check ("r_kpc", R_Kpc, False);
      end if;
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      declare
         Rs         : constant Real := Radius_Kpc / Concentration;
         Y          : constant Real := R_Kpc / Rs;
         Shape      : constant Real :=
           (if Y = 0.0 then 1.0 else Ln_1P (Y) / Y);
         Gm_Over_Rs : constant Real :=
           G_Kpc_Km2_S2_Per_Msun * (Mass_Msun / Rs);
      begin
         return
           Finite_Result (-(Gm_Over_Rs / Nfw_M (Concentration)) * Shape);
      end;
   end Nfw_Potential_Km2_S2;

   function Nfw_Convert_Concentration
     (Concentration, Overdensity_From, Overdensity_To : Real) return Result
   is
      E : Error := Check ("concentration", Concentration, True);
      function G (X : Real) return Real is (Nfw_M (X) / (X * X * X));
   begin
      if E.Kind = Ok then
         E := Check ("overdensity_from", Overdensity_From, True);
      end if;
      if E.Kind = Ok then
         E := Check ("overdensity_to", Overdensity_To, True);
      end if;
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      declare
         Target : constant Real :=
           G (Concentration) * (Overdensity_To / Overdensity_From);
         Lo     : Real := Concentration;
         Hi     : Real := Concentration;
         Steps  : Natural := 0;
         No_Bracket : constant Result :=
           (False,
            No_Convergence_Error
              ("no bracket for the concentration within the step limit"));
      begin
         if Is_Nan (Target)
           or else Target <= 0.0
           or else not Is_Finite (Target)
         then
            return
              (False,
               No_Value_Error
                 ("the target density ratio is not finite and above 0"));
         end if;
         if G (Concentration) > Target then
            while G (Hi) > Target loop
               Lo := Hi;
               Hi := Hi * 2.0;
               Steps := Steps + 1;
               if Steps > 200 or else not Is_Finite (Hi) then
                  return No_Bracket;
               end if;
            end loop;
         else
            while G (Lo) < Target loop
               Hi := Lo;
               Lo := Lo / 2.0;
               Steps := Steps + 1;
               if Steps > 200 or else Lo = 0.0 then
                  return No_Bracket;
               end if;
            end loop;
         end if;
         for Unused in 1 .. 200 loop
            declare
               Mid : constant Real := 0.5 * (Lo + Hi);
            begin
               if G (Mid) > Target then
                  Lo := Mid;
               else
                  Hi := Mid;
               end if;
            end;
         end loop;
         return Finite_Result (0.5 * (Lo + Hi));
      end;
   end Nfw_Convert_Concentration;

   function Same_Key (A : String; B : String) return Boolean is
      Last : Natural := A'Last;
   begin
      while Last >= A'First and then A (Last) = ' ' loop
         Last := Last - 1;
      end loop;
      return A (A'First .. Last) = B;
   end Same_Key;

   procedure Concentration_Relation_By_Key
     (Key : String; Item : out Concentration_Relation; Found : out Boolean) is
   begin
      Found := True;
      if Same_Key (Duffy2008_200c_Full_Z0_2.Key, Key) then
         Item := Duffy2008_200c_Full_Z0_2;
      elsif Same_Key (Dutton_Maccio2014_Nfw_200c.Key, Key) then
         Item := Dutton_Maccio2014_Nfw_200c;
      elsif Same_Key (Dutton_Maccio2014_Nfw_Vir.Key, Key) then
         Item := Dutton_Maccio2014_Nfw_Vir;
      else
         Item := Duffy2008_200c_Full_Z0_2;
         Found := False;
      end if;
   end Concentration_Relation_By_Key;

   procedure Multiplicity_Set_By_Key
     (Key : String; Item : out Multiplicity_Set; Found : out Boolean) is
   begin
      Item := Tinker2008_Table2_Multiple200;
      Found := Same_Key (Tinker2008_Table2_Multiple200.Key, Key);
   end Multiplicity_Set_By_Key;

   function Halo_Concentration
     (Relation : Concentration_Relation; Mass_Msun_Per_H, Z : Real)
      return Result
   is
      E : Error := Check ("mass_msun_per_h", Mass_Msun_Per_H, True);
   begin
      if E.Kind = Ok then
         E := Check ("z", Z, False);
      end if;
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      declare
         Ratio : constant Real :=
           Mass_Msun_Per_H / F (Relation.Pivot_Mass_Msun_Per_H);
         Opz   : constant Real := 1.0 + Z;
         Conc  : Real;
      begin
         if not Relation.Log_Linear then
            Conc :=
              F (Relation.A.Value)
              * Powf (Ratio, F (Relation.B.Value))
              * Powf (Opz, F (Relation.D.Value));
         else
            declare
               A_Z : constant Real :=
                 F (Relation.A_Inf)
                 + F (Relation.A_0 - Relation.A_Inf)
                   * Exp (-(F (Relation.K) * Powf (Z, F (Relation.P))));
               B_Z : constant Real :=
                 F (Relation.B_0) + F (Relation.B_1) * Z;
            begin
               Conc := Powf (F (10.0), A_Z + B_Z * Log10 (Ratio));
            end;
         end if;
         if Is_Finite (Conc) then
            return (True, Conc);
         end if;
         return
           (False, No_Value_Error ("the concentration is not finite"));
      end;
   end Halo_Concentration;

   function Halo_Multiplicity
     (Set : Multiplicity_Set; Sigma, Z : Real) return Result
   is
      E : Error := Check ("sigma", Sigma, True);
   begin
      if E.Kind = Ok then
         E := Check ("z", Z, False);
      end if;
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      declare
         Opz : constant Real := 1.0 + Z;
         function At_Z (V, Ex : Long_Float) return Real
         is (F (V) * Powf (Opz, F (Ex)));
         Amp   : constant Real := At_Z (Set.A_Amp, Set.Z_Exponents (1));
         Slope : constant Real := At_Z (Set.A_Slope, Set.Z_Exponents (2));
         Scale : constant Real := At_Z (Set.B_Scale, Set.Z_Exponents (3));
         Cut   : constant Real := At_Z (Set.C_Cut, Set.Z_Exponents (4));
         Arg   : constant Real := Cut / (Sigma * Sigma);
      begin
         if Arg > F (800.0) then
            return (True, 0.0);
         end if;
         declare
            Shape : constant Real := Powf (Sigma / Scale, -Slope) + 1.0;
            Value : constant Real := Amp * Shape * Exp (-Arg);
         begin
            if Is_Finite (Value) then
               return (True, Value);
            end if;
            return
              (False, No_Value_Error ("the multiplicity is not finite"));
         end;
      end;
   end Halo_Multiplicity;
end Ricemath_Cosmo.Halo;
