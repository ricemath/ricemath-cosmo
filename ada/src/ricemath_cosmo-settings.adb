with Ada.Environment_Variables;
with Ada.Streams.Stream_IO;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;

package body Ricemath_Cosmo.Settings
  with SPARK_Mode => Off
is
   use type Interfaces.Unsigned_64;

   Big : constant Long_Float := Long_Float'Last;

   type Slot is
     (Sl_Parameters,
      Sl_H0,
      Sl_Om0,
      Sl_Ob_H2,
      Sl_Ns,
      Sl_Sigma8,
      Sl_T_Cmb0,
      Sl_N_Eff,
      Sl_Include_Radiation,
      Sl_W0,
      Sl_Wa,
      Sl_Halo_Overdensity,
      Sl_Halo_Reference,
      Sl_Concentration,
      Sl_Ca,
      Sl_Cb,
      Sl_Cd,
      Sl_Ca0,
      Sl_Ca_Inf,
      Sl_Ck,
      Sl_Cp,
      Sl_Cb0,
      Sl_Cb1,
      Sl_Cpivot,
      Sl_Cscatter,
      Sl_Multiplicity,
      Sl_Ma,
      Sl_Mslope,
      Sl_Mb,
      Sl_Mc,
      Sl_Mz0,
      Sl_Mz1,
      Sl_Mz2,
      Sl_Mz3);

   function Name (Item : Halo_Reference_Kind) return String
   is (case Item is
         when Critical    => "critical",
         when Mean        => "mean",
         when Virial_Bn98 => "virial_bn98");

   subtype Key_Slots_1 is Slot range Sl_Parameters .. Sl_Wa;
   subtype Key_Slots_2 is Slot range Sl_Halo_Overdensity .. Sl_Cb0;
   subtype Key_Slots_3 is Slot range Sl_Cb1 .. Sl_Mz3;

   function Key_Name_1 (Sl : Key_Slots_1) return String
   is (case Sl is
         when Sl_Parameters        => "parameters",
         when Sl_H0                => "parameters.h0",
         when Sl_Om0               => "parameters.om0",
         when Sl_Ob_H2             => "parameters.ob_h2",
         when Sl_Ns                => "parameters.n_s",
         when Sl_Sigma8            => "parameters.sigma8",
         when Sl_T_Cmb0            => "parameters.t_cmb0",
         when Sl_N_Eff             => "parameters.n_eff",
         when Sl_Include_Radiation => "include_radiation",
         when Sl_W0                => "w0",
         when Sl_Wa                => "wa");

   function Key_Name_2 (Sl : Key_Slots_2) return String
   is (case Sl is
         when Sl_Halo_Overdensity => "halo_overdensity",
         when Sl_Halo_Reference   => "halo_reference",
         when Sl_Concentration    => "concentration_relation",
         when Sl_Ca               => "concentration_relation.a",
         when Sl_Cb               => "concentration_relation.b",
         when Sl_Cd               => "concentration_relation.d",
         when Sl_Ca0              => "concentration_relation.a_0",
         when Sl_Ca_Inf           => "concentration_relation.a_inf",
         when Sl_Ck               => "concentration_relation.k",
         when Sl_Cp               => "concentration_relation.p",
         when Sl_Cb0              => "concentration_relation.b_0");

   function Key_Name_3 (Sl : Key_Slots_3) return String
   is (case Sl is
         when Sl_Cb1          => "concentration_relation.b_1",
         when Sl_Cpivot       =>
           "concentration_relation.pivot_mass_msun_per_h",
         when Sl_Cscatter     => "concentration_relation.scatter_log10_c",
         when Sl_Multiplicity => "multiplicity_function",
         when Sl_Ma           => "multiplicity_function.a_amp",
         when Sl_Mslope       => "multiplicity_function.a_slope",
         when Sl_Mb           => "multiplicity_function.b_scale",
         when Sl_Mc           => "multiplicity_function.c_cut",
         when Sl_Mz0          => "multiplicity_function.z_exponents_0",
         when Sl_Mz1          => "multiplicity_function.z_exponents_1",
         when Sl_Mz2          => "multiplicity_function.z_exponents_2",
         when Sl_Mz3          => "multiplicity_function.z_exponents_3");

   function Key_Name (Sl : Slot) return String
   is (if Sl in Key_Slots_1
       then Key_Name_1 (Sl)
       elsif Sl in Key_Slots_2
       then Key_Name_2 (Sl)
       else Key_Name_3 (Sl));

   function Is_Select (Sl : Slot) return Boolean
   is (Sl
       in Sl_Parameters
        | Sl_Halo_Reference
        | Sl_Concentration
        | Sl_Multiplicity);

   --  The keys that have a key_sd form.
   function Has_Sd (Sl : Slot) return Boolean
   is (Sl in Sl_H0 .. Sl_N_Eff | Sl_W0 | Sl_Wa | Sl_Ca | Sl_Cb | Sl_Cd);

   --  The range of a key: lower end, if it is open, upper end.
   function Lo (Sl : Slot) return Long_Float
   is (case Sl is
         when Sl_H0
            | Sl_Om0
            | Sl_Ob_H2
            | Sl_Sigma8
            | Sl_Halo_Overdensity
            | Sl_Cpivot                                                 => 0.0,
         when Sl_T_Cmb0 | Sl_N_Eff | Sl_Include_Radiation | Sl_Cscatter => 0.0,
         when others                                                    =>
           -Big);

   function Lo_Open (Sl : Slot) return Boolean
   is (Sl
       in Sl_H0
        | Sl_Om0
        | Sl_Ob_H2
        | Sl_Sigma8
        | Sl_Halo_Overdensity
        | Sl_Cpivot);

   function Hi (Sl : Slot) return Long_Float
   is (case Sl is
         when Sl_Om0 | Sl_Include_Radiation => 1.0,
         when others                        => Big);

   procedure Lookup
     (Key : String; Sl : out Slot; Is_Sd : out Boolean; Found : out Boolean) is
   begin
      Sl := Sl_Parameters;
      Is_Sd := False;
      Found := False;
      for C in Slot loop
         if Key_Name (C) = Key then
            Sl := C;
            Found := True;
            return;
         end if;
      end loop;
      if Key'Length > 3 and then Key (Key'Last - 2 .. Key'Last) = "_sd" then
         for C in Slot loop
            if Has_Sd (C)
              and then Key_Name (C) = Key (Key'First .. Key'Last - 3)
            then
               Sl := C;
               Is_Sd := True;
               Found := True;
               return;
            end if;
         end loop;
      end if;
   end Lookup;

   function Trim_Key (Key : String) return String
   is (Ada.Strings.Fixed.Trim (Key, Ada.Strings.Right));

   function Default_Settings return Cosmo_Settings is
   begin
      return (others => <>);
   end Default_Settings;

   function Set_Sd (N : PS.Set_Number) return Long_Float
   is (Long_Float'Max (N.Err_Plus, N.Err_Minus));

   function Accepts (S : Cosmo_Settings; Sl : Slot) return Boolean
   is (case Sl is
         when Sl_Ca | Sl_Cb | Sl_Cd                                =>
           not S.Concentration_Relation.Log_Linear,
         when Sl_Ca0 | Sl_Ca_Inf | Sl_Ck | Sl_Cp | Sl_Cb0 | Sl_Cb1 =>
           S.Concentration_Relation.Log_Linear,
         when others                                               => True);

   function Conc_Value
     (S : Cosmo_Settings; Sl : Slot; Good : out Boolean) return Long_Float
   is
      F : H.Concentration_Relation renames S.Concentration_Relation;
   begin
      Good := Accepts (S, Sl);
      if not Good then
         return 0.0;
      end if;
      return
        (case Sl is
           when Sl_Ca     => F.A.Value,
           when Sl_Cb     => F.B.Value,
           when Sl_Cd     => F.D.Value,
           when Sl_Ca0    => F.A_0,
           when Sl_Ca_Inf => F.A_Inf,
           when Sl_Ck     => F.K,
           when Sl_Cp     => F.P,
           when Sl_Cb0    => F.B_0,
           when others    => F.B_1);
   end Conc_Value;

   function Mult_Value (M : H.Multiplicity_Set; Sl : Slot) return Long_Float
   is (case Sl is
         when Sl_Ma     => M.A_Amp,
         when Sl_Mslope => M.A_Slope,
         when Sl_Mb     => M.B_Scale,
         when Sl_Mc     => M.C_Cut,
         when Sl_Mz0    => M.Z_Exponents (1),
         when Sl_Mz1    => M.Z_Exponents (2),
         when Sl_Mz2    => M.Z_Exponents (3),
         when others    => M.Z_Exponents (4));

   function Value_Of
     (S : Cosmo_Settings; Sl : Slot; Good : out Boolean) return Long_Float
   is
      P : PS.Cosmology_Set renames S.Parameters;
      F : H.Concentration_Relation renames S.Concentration_Relation;
      M : H.Multiplicity_Set renames S.Multiplicity_Function;
   begin
      Good := True;
      case Sl is
         when Sl_Ca
            | Sl_Cb
            | Sl_Cd
            | Sl_Ca0
            | Sl_Ca_Inf
            | Sl_Ck
            | Sl_Cp
            | Sl_Cb0
            | Sl_Cb1                                             =>
            return Conc_Value (S, Sl, Good);

         when Sl_H0                                              =>
            return P.H0.Value;

         when Sl_Om0                                             =>
            return P.Om0.Value;

         when Sl_Ob_H2                                           =>
            return P.Ob_H2.Value;

         when Sl_Ns                                              =>
            return P.N_S.Value;

         when Sl_Sigma8                                          =>
            return P.Sigma8.Value;

         when Sl_T_Cmb0                                          =>
            Good := P.Has_T_Cmb0;
            return P.T_Cmb0;

         when Sl_N_Eff                                           =>
            Good := P.Has_N_Eff;
            return P.N_Eff;

         when Sl_Include_Radiation                               =>
            return (if S.Include_Radiation then 1.0 else 0.0);

         when Sl_W0                                              =>
            return S.W0.Value;

         when Sl_Wa                                              =>
            return S.Wa.Value;

         when Sl_Halo_Overdensity                                =>
            return S.Halo_Overdensity;

         when Sl_Halo_Reference                                  =>
            return Long_Float (Halo_Reference_Kind'Pos (S.Halo_Reference));

         when Sl_Cpivot                                          =>
            return F.Pivot_Mass_Msun_Per_H;

         when Sl_Cscatter                                        =>
            Good := F.Has_Scatter;
            return F.Scatter_Log10_C;

         when Sl_Ma
            | Sl_Mslope
            | Sl_Mb
            | Sl_Mc
            | Sl_Mz0
            | Sl_Mz1
            | Sl_Mz2
            | Sl_Mz3                                             =>
            return Mult_Value (M, Sl);

         when Sl_Parameters | Sl_Concentration | Sl_Multiplicity =>
            Good := False;
            return 0.0;
      end case;
   end Value_Of;

   function Sd_Of
     (S : Cosmo_Settings; Sl : Slot; Good : out Boolean) return Long_Float
   is
      P : PS.Cosmology_Set renames S.Parameters;
      F : H.Concentration_Relation renames S.Concentration_Relation;
   begin
      Good := True;
      case Sl is
         when Sl_Ca | Sl_Cb | Sl_Cd =>
            declare
               C : constant H.Coefficient :=
                 (case Sl is
                    when Sl_Ca  => F.A,
                    when Sl_Cb  => F.B,
                    when others => F.D);
            begin
               Good := not F.Log_Linear and then C.Has_Std_Dev;
               return C.Std_Dev;
            end;

         when Sl_H0                 =>
            return Set_Sd (P.H0);

         when Sl_Om0                =>
            return Set_Sd (P.Om0);

         when Sl_Ob_H2              =>
            return Set_Sd (P.Ob_H2);

         when Sl_Ns                 =>
            return Set_Sd (P.N_S);

         when Sl_Sigma8             =>
            return Set_Sd (P.Sigma8);

         when Sl_T_Cmb0             =>
            Good := P.Has_T_Cmb0;
            return S.T_Cmb0_Sd;

         when Sl_N_Eff              =>
            Good := P.Has_N_Eff;
            return S.N_Eff_Sd;

         when Sl_W0                 =>
            return S.W0.Std_Dev;

         when Sl_Wa                 =>
            return S.Wa.Std_Dev;

         when others                =>
            Good := False;
            return 0.0;
      end case;
   end Sd_Of;

   procedure Put_Coefficient (C : in out H.Coefficient; V : Long_Float) is
   begin
      C.Value := V;
      if C.Has_Std_Dev then
         C.Std_Dev := 0.0;
      end if;
   end Put_Coefficient;

   procedure Put_Conc
     (F : in out H.Concentration_Relation; Sl : Slot; V : Long_Float) is
   begin
      case Sl is
         when Sl_Ca     =>
            Put_Coefficient (F.A, V);

         when Sl_Cb     =>
            Put_Coefficient (F.B, V);

         when Sl_Cd     =>
            Put_Coefficient (F.D, V);

         when Sl_Ca0    =>
            F.A_0 := V;

         when Sl_Ca_Inf =>
            F.A_Inf := V;

         when Sl_Ck     =>
            F.K := V;

         when Sl_Cp     =>
            F.P := V;

         when Sl_Cb0    =>
            F.B_0 := V;

         when others    =>
            F.B_1 := V;
      end case;
   end Put_Conc;

   procedure Put_Mult
     (M : in out H.Multiplicity_Set; Sl : Slot; V : Long_Float) is
   begin
      case Sl is
         when Sl_Ma     =>
            M.A_Amp := V;

         when Sl_Mslope =>
            M.A_Slope := V;

         when Sl_Mb     =>
            M.B_Scale := V;

         when Sl_Mc     =>
            M.C_Cut := V;

         when Sl_Mz0    =>
            M.Z_Exponents (1) := V;

         when Sl_Mz1    =>
            M.Z_Exponents (2) := V;

         when Sl_Mz2    =>
            M.Z_Exponents (3) := V;

         when others    =>
            M.Z_Exponents (4) := V;
      end case;
   end Put_Mult;

   --  Put an exact value; the standard deviation becomes 0.
   procedure Put_Value (S : in out Cosmo_Settings; Sl : Slot; V : Long_Float)
   is
      P : PS.Cosmology_Set renames S.Parameters;
      F : H.Concentration_Relation renames S.Concentration_Relation;
      M : H.Multiplicity_Set renames S.Multiplicity_Function;
   begin
      case Sl is
         when Sl_Ca
            | Sl_Cb
            | Sl_Cd
            | Sl_Ca0
            | Sl_Ca_Inf
            | Sl_Ck
            | Sl_Cp
            | Sl_Cb0
            | Sl_Cb1               =>
            Put_Conc (F, Sl, V);

         when Sl_H0                =>
            P.H0 := (V, 0.0, 0.0);

         when Sl_Om0               =>
            P.Om0 := (V, 0.0, 0.0);

         when Sl_Ob_H2             =>
            P.Ob_H2 := (V, 0.0, 0.0);

         when Sl_Ns                =>
            P.N_S := (V, 0.0, 0.0);

         when Sl_Sigma8            =>
            P.Sigma8 := (V, 0.0, 0.0);

         when Sl_T_Cmb0            =>
            P.T_Cmb0 := V;
            P.Has_T_Cmb0 := True;
            S.T_Cmb0_Sd := 0.0;

         when Sl_N_Eff             =>
            P.N_Eff := V;
            P.Has_N_Eff := True;
            S.N_Eff_Sd := 0.0;

         when Sl_Include_Radiation =>
            S.Include_Radiation := V /= 0.0;

         when Sl_W0                =>
            S.W0 := (V, 0.0);

         when Sl_Wa                =>
            S.Wa := (V, 0.0);

         when Sl_Halo_Overdensity  =>
            S.Halo_Overdensity := V;

         when Sl_Cpivot            =>
            F.Pivot_Mass_Msun_Per_H := V;

         when Sl_Cscatter          =>
            F.Scatter_Log10_C := V;
            F.Has_Scatter := True;

         when Sl_Ma
            | Sl_Mslope
            | Sl_Mb
            | Sl_Mc
            | Sl_Mz0
            | Sl_Mz1
            | Sl_Mz2
            | Sl_Mz3               =>
            Put_Mult (M, Sl, V);

         when Sl_Parameters
            | Sl_Halo_Reference
            | Sl_Concentration
            | Sl_Multiplicity      =>
            null;
      end case;
   end Put_Value;

   procedure Put_Sd
     (S    : in out Cosmo_Settings;
      Sl   : Slot;
      Sd   : Long_Float;
      Kind : out Config_Error_Kind;
      Good : out Boolean)
   is
      P : PS.Cosmology_Set renames S.Parameters;
      F : H.Coefficient;
   begin
      Kind := Unknown_Key;
      Good := True;
      case Sl is
         when Sl_Ca | Sl_Cb | Sl_Cd =>
            F := (Value => 0.0, Std_Dev => Sd, Has_Std_Dev => True);
            if Sl = Sl_Ca then
               F.Value := S.Concentration_Relation.A.Value;
               S.Concentration_Relation.A := F;
            elsif Sl = Sl_Cb then
               F.Value := S.Concentration_Relation.B.Value;
               S.Concentration_Relation.B := F;
            else
               F.Value := S.Concentration_Relation.D.Value;
               S.Concentration_Relation.D := F;
            end if;

         when Sl_H0                 =>
            P.H0.Err_Plus := Sd;
            P.H0.Err_Minus := Sd;

         when Sl_Om0                =>
            P.Om0.Err_Plus := Sd;
            P.Om0.Err_Minus := Sd;

         when Sl_Ob_H2              =>
            P.Ob_H2.Err_Plus := Sd;
            P.Ob_H2.Err_Minus := Sd;

         when Sl_Ns                 =>
            P.N_S.Err_Plus := Sd;
            P.N_S.Err_Minus := Sd;

         when Sl_Sigma8             =>
            P.Sigma8.Err_Plus := Sd;
            P.Sigma8.Err_Minus := Sd;

         when Sl_T_Cmb0             =>
            Good := P.Has_T_Cmb0;
            if Good then
               S.T_Cmb0_Sd := Sd;
            end if;

         when Sl_N_Eff              =>
            Good := P.Has_N_Eff;
            if Good then
               S.N_Eff_Sd := Sd;
            end if;

         when Sl_W0                 =>
            S.W0.Std_Dev := Sd;

         when Sl_Wa                 =>
            S.Wa.Std_Dev := Sd;

         when others                =>
            Good := False;
      end case;
   end Put_Sd;

   procedure Select_Named
     (S    : in out Cosmo_Settings;
      Sl   : Slot;
      Item : String;
      Kind : out Config_Error_Kind;
      Good : out Boolean)
   is
      Found : Boolean;
   begin
      Kind := Unknown_Set;
      Good := False;
      case Sl is
         when Sl_Parameters     =>
            declare
               Set : PS.Cosmology_Set;
               Err : constant Error := PS.Cosmology_Set_By_Key (Item, Set);
            begin
               if Err.Kind = Ok then
                  S.Parameters := Set;
                  S.T_Cmb0_Sd := 0.0;
                  S.N_Eff_Sd := 0.0;
                  Good := True;
               end if;
            end;

         when Sl_Halo_Reference =>
            for R in Halo_Reference_Kind loop
               if Name (R) = Item then
                  S.Halo_Reference := R;
                  Good := True;
               end if;
            end loop;

         when Sl_Concentration  =>
            declare
               R : H.Concentration_Relation;
            begin
               H.Concentration_Relation_By_Key (Item, R, Found);
               if Found then
                  S.Concentration_Relation := R;
                  Good := True;
               end if;
            end;

         when others            =>
            declare
               R : H.Multiplicity_Set;
            begin
               H.Multiplicity_Set_By_Key (Item, R, Found);
               if Found then
                  S.Multiplicity_Function := R;
                  Good := True;
               end if;
            end;
      end case;
   end Select_Named;

   procedure Check_Range
     (Sl   : Slot;
      V    : Long_Float;
      Kind : out Config_Error_Kind;
      Good : out Boolean)
   is
      Lo_Ok   : constant Boolean :=
        (if Lo_Open (Sl) then V > Lo (Sl) else V >= Lo (Sl));
      Flag_Ok : constant Boolean :=
        Sl /= Sl_Include_Radiation
        or else (V = 0.0 and then Long_Float'Copy_Sign (1.0, V) > 0.0)
        or else V = 1.0;
   begin
      Kind := Out_Of_Range;
      Good := Lo_Ok and then V <= Hi (Sl) and then Flag_Ok;
   end Check_Range;

   procedure Apply_One
     (S     : in out Cosmo_Settings;
      Sl    : Slot;
      Is_Sd : Boolean;
      Val   : String;
      Kind  : out Config_Error_Kind;
      Good  : out Boolean)
   is
      V : Long_Float;
   begin
      Good := False;
      if Is_Select (Sl) then
         Select_Named (S, Sl, Val, Kind, Good);
         return;
      elsif not Parse_Number (Val, V) then
         Kind := Bad_Number;
         return;
      elsif not Accepts (S, Sl) then
         Kind := Unknown_Key;
         return;
      elsif Is_Sd then
         if V < 0.0 then
            Kind := Negative_Std_Dev;
         else
            Put_Sd (S, Sl, V, Kind, Good);
         end if;
         return;
      end if;
      Check_Range (Sl, V, Kind, Good);
      if Good then
         Put_Value (S, Sl, V);
      end if;
   end Apply_One;

   function Err_Of (Kind : Config_Error_Kind) return Config_Error
   is (Make_Error (Kind));

   procedure Get
     (S     : Cosmo_Settings;
      Key   : String;
      Value : out Long_Float;
      Err   : out Config_Error)
   is
      Sl                 : Slot;
      Is_Sd, Found, Good : Boolean;
   begin
      Value := 0.0;
      Err := No_Error;
      Lookup (Key, Sl, Is_Sd, Found);
      if not Found then
         Err := Err_Of (Unknown_Key);
      elsif Sl in Sl_Parameters | Sl_Concentration | Sl_Multiplicity then
         Err := Err_Of (Not_Supported);
      else
         if Is_Sd then
            Value := Sd_Of (S, Sl, Good);
         else
            Value := Value_Of (S, Sl, Good);
         end if;
         if not Good then
            Value := 0.0;
            Err := Err_Of (Unknown_Key);
         end if;
      end if;
   end Get;

   procedure Set
     (S     : in out Cosmo_Settings;
      Key   : String;
      Value : Long_Float;
      Err   : out Config_Error)
   is
      Sl                 : Slot;
      Is_Sd, Found, Good : Boolean;
      Kind               : Config_Error_Kind;
      W                  : Cosmo_Settings := S;
   begin
      Err := No_Error;
      Lookup (Key, Sl, Is_Sd, Found);
      if not Found then
         Err := Err_Of (Unknown_Key);
      elsif Is_Select (Sl) then
         Err := Err_Of (Not_Supported);
      elsif Value not in -Big .. Big then
         Err := Err_Of (Bad_Number);
      elsif not Accepts (W, Sl) then
         Err := Err_Of (Unknown_Key);
      elsif Is_Sd then
         if Value < 0.0 then
            Err := Err_Of (Negative_Std_Dev);
            return;
         end if;
         Put_Sd (W, Sl, Value, Kind, Good);
         if Good then
            S := W;
         else
            Err := Err_Of (Kind);
         end if;
      else
         Check_Range (Sl, Value, Kind, Good);
         if Good then
            Put_Value (W, Sl, Value);
            S := W;
         else
            Err := Err_Of (Kind);
         end if;
      end if;
   end Set;

   procedure Set_Fraction
     (S        : in out Cosmo_Settings;
      Key      : String;
      Num, Den : Long_Long_Integer;
      Err      : out Config_Error)
   is
      Good, Is_Sd, Found : Boolean;
      Sl                 : Slot;
      V                  : constant Long_Float := Fraction (Num, Den, Good);
   begin
      if Good then
         Set (S, Key, V, Err);
         return;
      end if;
      Lookup (Key, Sl, Is_Sd, Found);
      Err := Err_Of (if Found then Bad_Number else Unknown_Key);
   end Set_Fraction;

   procedure Set_Named
     (S : in out Cosmo_Settings; Key, Item : String; Err : out Config_Error)
   is
      Sl                 : Slot;
      Is_Sd, Found, Good : Boolean;
      Kind               : Config_Error_Kind;
   begin
      Err := No_Error;
      Lookup (Key, Sl, Is_Sd, Found);
      if not Found or else Is_Sd or else not Is_Select (Sl) then
         Err := Err_Of (Unknown_Key);
         return;
      end if;
      Select_Named (S, Sl, Item, Kind, Good);
      if not Good then
         Err := Err_Of (Kind);
      end if;
   end Set_Named;

   procedure Validate (S : Cosmo_Settings; Err : out Config_Error) is
      V, Sd     : Long_Float;
      Good, Rok : Boolean;
      Kind      : Config_Error_Kind;
   begin
      Err := No_Error;
      for Sl in Slot loop
         if not Is_Select (Sl) then
            V := Value_Of (S, Sl, Good);
            if Good then
               Check_Range (Sl, V, Kind, Rok);
               if not Rok then
                  Err := Err_Of (Kind);
                  return;
               end if;
            end if;
            Sd := Sd_Of (S, Sl, Good);
            if Good and then not (Sd >= 0.0 and then Sd <= Big) then
               Err := Err_Of (Negative_Std_Dev);
               return;
            end if;
         end if;
      end loop;
   end Validate;

   -----------
   -- Apply --
   -----------

   function Sub (Text : String; S, E : Natural) return String
   is (Text (Text'First + S .. Text'First + E - 1));

   procedure Apply_Text
     (S     : in out Cosmo_Settings;
      Text  : String;
      Env   : Boolean;
      Count : out Natural;
      Err   : out Config_Error)
   is
      Entries  : Entry_Vectors.Vector;
      Scan_Err : Config_Error;
      Work     : Cosmo_Settings := S;
      Good     : Boolean;
   begin
      Count := 0;
      Err := No_Error;
      Scan (Text, Env, 0, Entries, Scan_Err);
      for I in Entries.First_Index .. Entries.Last_Index loop
         declare
            E   : constant Entry_Record := Entries (I);
            Key : constant String := Full_Key (Text, E, Good);
         begin
            if not E.Header then
               if not Good then
                  Err := Make_Error (Unknown_Key, E.Line, E.Ks, E.Ke);
                  return;
               end if;
               for J in Entries.First_Index .. I - 1 loop
                  declare
                     P  : constant Entry_Record := Entries (J);
                     Ok : Boolean;
                  begin
                     if not P.Header
                       and then Full_Key (Text, P, Ok) = Key
                       and then Ok
                     then
                        Err := Make_Error (Duplicate_Key, E.Line, E.Ks, E.Ke);
                        return;
                     end if;
                  end;
               end loop;
            end if;
         end;
      end loop;
      if not Scan_Err.Ok then
         Err := Scan_Err;
         return;
      end if;
      for Phase in 1 .. 3 loop
         for E of Entries loop
            if not E.Header then
               declare
                  Key   : constant String := Full_Key (Text, E, Good);
                  Sl    : Slot;
                  Is_Sd : Boolean;
                  Found : Boolean;
                  Kind  : Config_Error_Kind;
                  Pri   : Positive := 2;
               begin
                  Lookup (Key, Sl, Is_Sd, Found);
                  if not Found then
                     Err := Make_Error (Unknown_Key, E.Line, E.Ks, E.Ke);
                     return;
                  end if;
                  if Is_Select (Sl) then
                     Pri := 1;
                  elsif Is_Sd then
                     Pri := 3;
                  end if;
                  if Pri = Phase then
                     Apply_One
                       (Work, Sl, Is_Sd, Sub (Text, E.Vs, E.Ve), Kind, Good);
                     if not Good then
                        if Kind = Unknown_Key then
                           Err := Make_Error (Kind, E.Line, E.Ks, E.Ke);
                        else
                           Err := Make_Error (Kind, E.Line, E.Vs, E.Ve);
                        end if;
                        return;
                     end if;
                     Count := Count + 1;
                  end if;
               end;
            end if;
         end loop;
      end loop;
      S := Work;
   end Apply_Text;

   procedure Apply_Yaml
     (S     : in out Cosmo_Settings;
      Text  : String;
      Count : out Natural;
      Err   : out Config_Error) is
   begin
      Apply_Text (S, Text, False, Count, Err);
      if not Err.Ok then
         Count := 0;
      end if;
   end Apply_Yaml;

   procedure Apply_Env_Text
     (S     : in out Cosmo_Settings;
      Text  : String;
      Count : out Natural;
      Err   : out Config_Error) is
   begin
      Apply_Text (S, Text, True, Count, Err);
      if not Err.Ok then
         Count := 0;
      end if;
   end Apply_Env_Text;

   procedure Apply_Env_Var
     (S                   : in out Cosmo_Settings;
      Var_Name, Var_Value : String;
      Applied             : out Boolean;
      Err                 : out Config_Error)
   is
      Pre                : constant String := Env_Prefix;
      Sl                 : Slot;
      Is_Sd, Found, Good : Boolean;
      Kind               : Config_Error_Kind;
      W                  : Cosmo_Settings := S;
   begin
      Applied := False;
      Err := No_Error;
      if Var_Name'Length < Pre'Length
        or else Var_Name (Var_Name'First .. Var_Name'First + Pre'Length - 1)
                /= Pre
      then
         return;
      end if;
      declare
         Key : constant String :=
           Env_Key
             (Var_Name (Var_Name'First + Pre'Length .. Var_Name'Last), Good);
      begin
         if not Good then
            Err := Err_Of (Unknown_Key);
            return;
         end if;
         Lookup (Key, Sl, Is_Sd, Found);
         if not Found then
            Err := Err_Of (Unknown_Key);
            return;
         end if;
      end;
      Apply_One
        (W,
         Sl,
         Is_Sd,
         Ada.Strings.Fixed.Trim (Var_Value, Ada.Strings.Both),
         Kind,
         Good);
      if Good then
         S := W;
         Applied := True;
      else
         Err := Err_Of (Kind);
      end if;
   end Apply_Env_Var;

   procedure Settings_From_Yaml
     (Text : String; S : out Cosmo_Settings; Err : out Config_Error)
   is
      Count : Natural;
   begin
      S := Default_Settings;
      Apply_Yaml (S, Text, Count, Err);
      if not Err.Ok then
         S := Default_Settings;
      end if;
   end Settings_From_Yaml;

   procedure Settings_From_Env_Text
     (Text : String; S : out Cosmo_Settings; Err : out Config_Error)
   is
      Count : Natural;
   begin
      S := Default_Settings;
      Apply_Env_Text (S, Text, Count, Err);
      if not Err.Ok then
         S := Default_Settings;
      end if;
   end Settings_From_Env_Text;

   procedure Settings_From_File
     (Path    : String;
      S       : out Cosmo_Settings;
      Read_Ok : out Boolean;
      Err     : out Config_Error)
   is
      use Ada.Streams.Stream_IO;
      F : File_Type;
   begin
      S := Default_Settings;
      Err := No_Error;
      Read_Ok := False;
      Open (F, In_File, Path);
      declare
         Buf : String (1 .. Natural (Size (F)));
      begin
         String'Read (Stream (F), Buf);
         Close (F);
         Read_Ok := True;
         Settings_From_Yaml (Buf, S, Err);
      end;
   exception
      when others =>
         if Is_Open (F) then
            Close (F);
         end if;
   end Settings_From_File;

   procedure Settings_From_Env (S : out Cosmo_Settings; Err : out Config_Error)
   is
      Bad : Config_Error := No_Error;
      Cur : Cosmo_Settings := Default_Settings;

      procedure Visit (Var_Name, Var_Value : String) is
         Applied : Boolean;
         E       : Config_Error;
      begin
         if Bad.Ok then
            Apply_Env_Var (Cur, Var_Name, Var_Value, Applied, E);
            Bad := E;
         end if;
      end Visit;
   begin
      Ada.Environment_Variables.Iterate (Visit'Access);
      Err := Bad;
      S := (if Bad.Ok then Cur else Default_Settings);
   end Settings_From_Env;

   ----------
   -- Yaml --
   ----------

   function Yaml (S : Cosmo_Settings) return String is
      use Ada.Strings.Unbounded;
      Out_Text : Unbounded_String := To_Unbounded_String ("cosmo:" & ASCII.LF);

      function Has_Prefix (Key, Pre : String) return Boolean
      is (Key'Length >= Pre'Length
          and then Key (Key'First .. Key'First + Pre'Length - 1) = Pre);

      function Cite (Key : String) return String
      is (if Has_Prefix (Key, "parameters")
          then Trim_Key (S.Parameters.Key)
          elsif Has_Prefix (Key, "concentration_relation")
          then Trim_Key (S.Concentration_Relation.Key)
          elsif Has_Prefix (Key, "multiplicity_function")
          then Trim_Key (S.Multiplicity_Function.Key)
          else "library_choice");

      function Img (N : Long_Long_Integer) return String
      is (Ada.Strings.Fixed.Trim
            (Long_Long_Integer'Image (N), Ada.Strings.Left));

      function Select_Name (Sl : Slot) return String
      is (case Sl is
            when Sl_Parameters     => Trim_Key (S.Parameters.Key),
            when Sl_Halo_Reference => Name (S.Halo_Reference),
            when Sl_Concentration  => Trim_Key (S.Concentration_Relation.Key),
            when others            => Trim_Key (S.Multiplicity_Function.Key));
   begin
      for Sl in Slot loop
         declare
            Key   : constant String := Key_Name (Sl);
            C     : constant String := Cite (Key);
            Dot   : Natural := 0;
            Good  : Boolean;
            Sd_Ok : Boolean;
         begin
            for I in Key'Range loop
               if Key (I) = '.' and then Dot = 0 then
                  Dot := I;
               end if;
            end loop;
            declare
               Bare : constant String :=
                 (if Dot > 0 then Key (Dot + 1 .. Key'Last) else Key);
               Ind  : constant String := (if Dot > 0 then "    " else "  ");
               V    : constant Long_Float := Value_Of (S, Sl, Good);
               Sd   : constant Long_Float := Sd_Of (S, Sl, Sd_Ok);
               P, Q : Long_Long_Integer;
               Frac : Boolean;
            begin
               if Is_Select (Sl) then
                  if Sl = Sl_Halo_Reference then
                     Append
                       (Out_Text,
                        "  "
                        & Key
                        & ": "
                        & Select_Name (Sl)
                        & "   # "
                        & C
                        & ASCII.LF);
                  else
                     Append
                       (Out_Text,
                        "  "
                        & Key
                        & ":   # "
                        & C
                        & ASCII.LF
                        & "    set: "
                        & Select_Name (Sl)
                        & "   # "
                        & C
                        & ASCII.LF);
                  end if;
               elsif Accepts (S, Sl) and then Good then
                  Fraction_Text (V, P, Q, Frac);
                  Frac :=
                    Frac
                    and then (not Sd_Ok
                              or else Sd = 0.0
                              or else not Has_Sd (Sl));
                  if Frac then
                     Append
                       (Out_Text,
                        Ind
                        & Bare
                        & ": "
                        & Img (P)
                        & "/"
                        & Img (Q)
                        & "   # "
                        & C
                        & ASCII.LF);
                  else
                     Append
                       (Out_Text,
                        Ind
                        & Bare
                        & ": "
                        & Shortest (V)
                        & "   # "
                        & C
                        & ASCII.LF);
                  end if;
                  if Sd_Ok and then Sd /= 0.0 and then Has_Sd (Sl) then
                     Append
                       (Out_Text,
                        Ind
                        & Bare
                        & "_sd: "
                        & Shortest (Sd)
                        & "   # "
                        & C
                        & ASCII.LF);
                  end if;
               end if;
            end;
         end;
      end loop;
      return To_String (Out_Text);
   end Yaml;

   function Fingerprint (S : Cosmo_Settings) return Interfaces.Unsigned_64 is
      H64 : Interfaces.Unsigned_64 := 16#cbf29ce484222325#;
   begin
      for C of Yaml (S) loop
         H64 := H64 xor Interfaces.Unsigned_64 (Character'Pos (C));
         H64 := H64 * 16#100000001b3#;
      end loop;
      return H64;
   end Fingerprint;
end Ricemath_Cosmo.Settings;
