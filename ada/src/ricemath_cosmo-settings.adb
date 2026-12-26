with Ada.Environment_Variables;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Streams.Stream_IO;
with Ada.Text_IO;
with Ada.Directories;

package body Ricemath_Cosmo.Settings with
    SPARK_Mode => Off --  Floating point settings and text conversion.
is
   use M;
   use M.Types;
   use type Interfaces.Unsigned_64;

   package Lio is new Ada.Text_IO.Float_IO (Long_Float);

   type Slot is
     (Sl_Parameters, Sl_H0, Sl_Om0, Sl_Ob_H2, Sl_Ns, Sl_Sigma8, Sl_T_Cmb0,
      Sl_N_Eff, Sl_Include_Radiation, Sl_W0, Sl_Wa, Sl_Halo_Overdensity,
      Sl_Halo_Reference, Sl_Concentration, Sl_Ca, Sl_Cb, Sl_Cd, Sl_Ca0,
      Sl_Ca_Inf, Sl_Ck, Sl_Cp, Sl_Cb0, Sl_Cb1, Sl_Cpivot, Sl_Cscatter,
      Sl_Multiplicity, Sl_Ma, Sl_Mslope, Sl_Mb, Sl_Mc, Sl_Mz0, Sl_Mz1,
      Sl_Mz2, Sl_Mz3);

   type Range_Kind is (R_Any, R_Pos, R_Non_Neg, R_Om0, R_Flag);

   function Key_Name (Sl : Slot) return String
   is (case Sl is
         when Sl_Parameters         => "parameters",
         when Sl_H0                 => "parameters.h0",
         when Sl_Om0                => "parameters.om0",
         when Sl_Ob_H2              => "parameters.ob_h2",
         when Sl_Ns                 => "parameters.n_s",
         when Sl_Sigma8             => "parameters.sigma8",
         when Sl_T_Cmb0             => "parameters.t_cmb0",
         when Sl_N_Eff              => "parameters.n_eff",
         when Sl_Include_Radiation  => "include_radiation",
         when Sl_W0                 => "w0",
         when Sl_Wa                 => "wa",
         when Sl_Halo_Overdensity   => "halo_overdensity",
         when Sl_Halo_Reference     => "halo_reference",
         when Sl_Concentration      => "concentration_relation",
         when Sl_Ca                 => "concentration_relation.a",
         when Sl_Cb                 => "concentration_relation.b",
         when Sl_Cd                 => "concentration_relation.d",
         when Sl_Ca0                => "concentration_relation.a_0",
         when Sl_Ca_Inf             => "concentration_relation.a_inf",
         when Sl_Ck                 => "concentration_relation.k",
         when Sl_Cp                 => "concentration_relation.p",
         when Sl_Cb0                => "concentration_relation.b_0",
         when Sl_Cb1                => "concentration_relation.b_1",
         when Sl_Cpivot             =>
           "concentration_relation.pivot_mass_msun_per_h",
         when Sl_Cscatter           =>
           "concentration_relation.scatter_log10_c",
         when Sl_Multiplicity       => "multiplicity_function",
         when Sl_Ma                 => "multiplicity_function.a_amp",
         when Sl_Mslope             => "multiplicity_function.a_slope",
         when Sl_Mb                 => "multiplicity_function.b_scale",
         when Sl_Mc                 => "multiplicity_function.c_cut",
         when Sl_Mz0                => "multiplicity_function.z_exponents_0",
         when Sl_Mz1                => "multiplicity_function.z_exponents_1",
         when Sl_Mz2                => "multiplicity_function.z_exponents_2",
         when Sl_Mz3                => "multiplicity_function.z_exponents_3");

   function Has_Sd (Sl : Slot) return Boolean
   is (Sl in Sl_H0 .. Sl_W0 | Sl_Wa | Sl_Ca .. Sl_Cd
       and then Sl /= Sl_Include_Radiation);

   function Key_Range (Sl : Slot) return Range_Kind
   is (case Sl is
         when Sl_H0 | Sl_Ob_H2 | Sl_Sigma8 | Sl_Halo_Overdensity | Sl_Cpivot =>
           R_Pos,
         when Sl_Om0                                  => R_Om0,
         when Sl_T_Cmb0 | Sl_N_Eff | Sl_Cscatter      => R_Non_Neg,
         when Sl_Include_Radiation                    => R_Flag,
         when others                                  => R_Any);

   function Is_Select (Sl : Slot) return Boolean
   is (Sl in Sl_Parameters | Sl_Halo_Reference | Sl_Concentration
             | Sl_Multiplicity);

   function Name (R : Halo_Reference) return String
   is (case R is
         when Reference_Critical => "critical",
         when Reference_Mean     => "mean",
         when Reference_Bn98     => "virial_bn98");

   function Trimmed (S : String) return String
   is (Ada.Strings.Fixed.Trim (S, Ada.Strings.Right));

   function Err_Of
     (Kind : Config_Kind; Line : Natural := 0; Start, Finish : Natural := 0)
      return Config_Error
   is (Kind => Kind, Line => Line, Start => Start, Finish => Finish);

   function Default_Settings return Cosmo_Settings
   is (Parameters            => P.Planck2018_Tttee_Lowe_Lensing,
       W0                    => -1.0,
       Concentration         => H.Dutton_Maccio2014_Nfw_200c,
       Multiplicity_Function => H.Tinker2008_Table2_Delta200,
       others                => <>);

   --  Lookup: Is_Sd is True for a key with _sd.
   function Lookup (Key : String; Sl : out Slot; Is_Sd : out Boolean)
      return Boolean
   is
   begin
      Sl := Sl_Parameters;
      Is_Sd := False;
      for X in Slot loop
         if Key_Name (X) = Key then
            Sl := X;
            return True;
         end if;
      end loop;
      if Key'Length > 3 and then Key (Key'Last - 2 .. Key'Last) = "_sd" then
         declare
            Base : constant String := Key (Key'First .. Key'Last - 3);
         begin
            for X in Slot loop
               if Key_Name (X) = Base and then Has_Sd (X) then
                  Sl := X;
                  Is_Sd := True;
                  return True;
               end if;
            end loop;
         end;
      end if;
      return False;
   end Lookup;

   ----------------------------------------------------------------
   --  Numbers
   ----------------------------------------------------------------

   Fraction_Limit : constant Long_Long_Integer := 2 ** 53;

   function Fraction
     (Num, Den : Long_Long_Integer; Value : out Long_Float) return Boolean
   is
   begin
      Value := 0.0;
      if Den < 1 or else Den > Fraction_Limit then
         return False;
      end if;
      if abs Num > Fraction_Limit then
         return False;
      end if;
      Value := Long_Float (Num) / Long_Float (Den);
      return True;
   end Fraction;

   function Is_Digits (T : String) return Boolean is
   begin
      if T'Length = 0 then
         return False;
      end if;
      for C of T loop
         if C not in '0' .. '9' then
            return False;
         end if;
      end loop;
      return True;
   end Is_Digits;

   function Index_Of (T : String; C : Character) return Natural is
   begin
      for I in T'Range loop
         if T (I) = C then
            return I;
         end if;
      end loop;
      return 0;
   end Index_Of;

   function Parse_Fraction (V : String; Out_V : out Long_Float) return Boolean
   is
      Slash : constant Natural := Index_Of (V, '/');
      Neg   : Boolean := False;
      First : Natural := V'First;
      Pn, Qn : Long_Long_Integer;
   begin
      Out_V := 0.0;
      if Slash = 0 then
         return False;
      end if;
      if V (First) = '-' then
         Neg := True;
         First := First + 1;
      elsif V (First) = '+' then
         First := First + 1;
      end if;
      if not Is_Digits (V (First .. Slash - 1))
        or else not Is_Digits (V (Slash + 1 .. V'Last))
      then
         return False;
      end if;
      Pn := Long_Long_Integer'Value (V (First .. Slash - 1));
      Qn := Long_Long_Integer'Value (V (Slash + 1 .. V'Last));
      if Neg then
         Pn := -Pn;
      end if;
      return Fraction (Pn, Qn, Out_V);
   exception
      when Constraint_Error =>
         return False;
   end Parse_Fraction;

   --  A decimal number of the form [+-]d[.d][e[+-]d], finite.
   function Parse_Num (V : String; Out_V : out Long_Float) return Boolean is
      I     : Natural := V'First;
      Ip    : Natural;
      Neg   : Boolean := False;
      Int_S, Fr_S, Ex_S : Natural;
      Int_E, Fr_E, Ex_E : Natural;
   begin
      Out_V := 0.0;
      if Index_Of (V, '/') > 0 then
         return Parse_Fraction (V, Out_V);
      end if;
      if V'Length = 0 then
         return False;
      end if;
      if V (I) = '-' or else V (I) = '+' then
         Neg := V (I) = '-';
         I := I + 1;
      end if;
      Ip := I;
      Int_S := I;
      while I <= V'Last and then V (I) in '0' .. '9' loop
         I := I + 1;
      end loop;
      Int_E := I - 1;
      Fr_S := I + 1;
      Fr_E := I;
      if I <= V'Last and then V (I) = '.' then
         I := I + 1;
         Fr_S := I;
         while I <= V'Last and then V (I) in '0' .. '9' loop
            I := I + 1;
         end loop;
         Fr_E := I - 1;
      end if;
      if Int_E < Int_S and then Fr_E < Fr_S then
         return False;
      end if;
      Ex_S := 1;
      Ex_E := 0;
      if I <= V'Last and then (V (I) = 'e' or else V (I) = 'E') then
         I := I + 1;
         Ex_S := I;
         if I <= V'Last and then (V (I) = '-' or else V (I) = '+') then
            I := I + 1;
         end if;
         if I > V'Last or else V (I) not in '0' .. '9' then
            return False;
         end if;
         while I <= V'Last and then V (I) in '0' .. '9' loop
            I := I + 1;
         end loop;
         Ex_E := I - 1;
      end if;
      if I <= V'Last or else Ip > V'Last then
         return False;
      end if;
      declare
         Ip_T : constant String :=
           (if Int_E >= Int_S then V (Int_S .. Int_E) else "0");
         Fr_T : constant String :=
           (if Fr_E >= Fr_S then V (Fr_S .. Fr_E) else "0");
         Ex_T : constant String :=
           (if Ex_E >= Ex_S then "E" & V (Ex_S .. Ex_E) else "");
         X    : constant Long_Float :=
           Long_Float'Value (Ip_T & "." & Fr_T & Ex_T);
      begin
         if abs X > Long_Float'Last then
            return False;
         end if;
         Out_V := (if Neg then -X else X);
         return True;
      end;
   exception
      when Constraint_Error =>
         Out_V := 0.0;
         return False;
   end Parse_Num;

   --  The shortest digits that give V back: Ds (no trailing zeros), and the
   --  decimal exponent E of the first digit. V is positive.
   procedure Shortest
     (V : Long_Float; Ds : out String; Last : out Natural; E : out Integer)
   is
      Buf : String (1 .. 48) := [others => ' '];
      D17 : String (1 .. 17) := [others => '0'];
      N17 : Natural := 0;
      Ex  : Integer;
      Epos : Natural;
   begin
      Lio.Put (Buf, V, Aft => 16, Exp => 3);
      Epos := Index_Of (Buf, 'E');
      for I in Buf'First .. Epos - 1 loop
         if Buf (I) in '0' .. '9' and then N17 < 17 then
            N17 := N17 + 1;
            D17 (N17) := Buf (I);
         end if;
      end loop;
      Ex := Integer'Value (Trimmed (Buf (Epos + 1 .. Buf'Last)));
      for N in 1 .. 17 loop
         declare
            R     : String (1 .. N) := D17 (1 .. N);
            Carry : Boolean := D17 (N + 1 .. 17)'Length > 0
              and then N < 17 and then D17 (N + 1) >= '5';
            Ee    : Integer := Ex;
         begin
            if Carry then
               for I in reverse R'Range loop
                  if R (I) = '9' then
                     R (I) := '0';
                  else
                     R (I) := Character'Succ (R (I));
                     Carry := False;
                     exit;
                  end if;
               end loop;
               if Carry then
                  R := [1 => '1', others => '0'];
                  Ee := Ee + 1;
               end if;
            end if;
            declare
               Txt : constant String :=
                 R (1) & "." & (if N > 1 then R (2 .. N) else "0")
                 & "E" & Ada.Strings.Fixed.Trim (Integer'Image (Ee),
                                                  Ada.Strings.Left);
            begin
               if Long_Float'Value (Txt) = V then
                  Last := N;
                  while Last > 1 and then R (Last) = '0' loop
                     Last := Last - 1;
                  end loop;
                  Ds (Ds'First .. Ds'First + Last - 1) := R (1 .. Last);
                  E := Ee;
                  return;
               end if;
            end;
         end;
      end loop;
      Last := 17;
      Ds (Ds'First .. Ds'First + 16) := D17;
      E := Ex;
   end Shortest;

   function Shortest_Digits (V : Long_Float) return Natural is
      Ds   : String (1 .. 17);
      Last : Natural;
      E    : Integer;
   begin
      if V = 0.0 then
         return 1;
      end if;
      Shortest (abs V, Ds, Last, E);
      return Last;
   end Shortest_Digits;

   --  Plain decimal text of V, the shortest that gives V back.
   function Fmt (V : Long_Float) return String is
      Ds   : String (1 .. 17);
      Last : Natural;
      E    : Integer;
      Sign : constant String := (if V < 0.0 then "-" else "");
   begin
      if V = 0.0 then
         return "0";
      end if;
      Shortest (abs V, Ds, Last, E);
      if E >= 0 then
         if Last <= E + 1 then
            return Sign & Ds (1 .. Last) & [1 .. E + 1 - Last => '0'];
         end if;
         return Sign & Ds (1 .. E + 1) & "." & Ds (E + 2 .. Last);
      end if;
      return Sign & "0." & [1 .. -E - 1 => '0'] & Ds (1 .. Last);
   end Fmt;

   function Img (N : Long_Long_Integer) return String
   is (Ada.Strings.Fixed.Trim
         (Long_Long_Integer'Image (N), Ada.Strings.Left));

   function Fraction_Text
     (V : Long_Float; P_Out, Q_Out : out Long_Long_Integer) return Boolean
   is
      X, F : Long_Float;
      Pn   : Long_Long_Integer;
   begin
      P_Out := 0;
      Q_Out := 0;
      if abs V >= 4.5e15 or else V = Long_Float'Floor (V)
        or else Shortest_Digits (V) <= 15
      then
         return False;
      end if;
      for Q in 1 .. 100_000 loop
         X := V * Long_Float (Q);
         exit when abs X > 9.0e15;
         Pn := Long_Long_Integer (Long_Float'Rounding (X));
         if Fraction (Pn, Long_Long_Integer (Q), F) and then F = V then
            P_Out := Pn;
            Q_Out := Long_Long_Integer (Q);
            return True;
         end if;
      end loop;
      return False;
   end Fraction_Text;

   ----------------------------------------------------------------
   --  Slots
   ----------------------------------------------------------------

   function Set_Sd (N : P.Set_Number) return Long_Float
   is (Long_Float'Max (N.Err_Plus, N.Err_Minus));

   function Is_Power (S : Cosmo_Settings) return Boolean
   is (not S.Concentration.Log_Linear);

   function Accepts (S : Cosmo_Settings; Sl : Slot) return Boolean
   is (case Sl is
         when Sl_Ca | Sl_Cb | Sl_Cd =>
           Is_Power (S),
         when Sl_Ca0 | Sl_Ca_Inf | Sl_Ck | Sl_Cp | Sl_Cb0 | Sl_Cb1 =>
           not Is_Power (S),
         when others => True);

   function B2f (B : Boolean) return Long_Float
   is (if B then 1.0 else 0.0);

   function Value_Of
     (S : Cosmo_Settings; Sl : Slot; V : out Long_Float) return Boolean
   is
      F : H.Concentration_Relation renames S.Concentration;
      Pa : P.Cosmology_Set renames S.Parameters;
      Mu : H.Multiplicity_Set renames S.Multiplicity_Function;
   begin
      V := 0.0;
      case Sl is
         when Sl_Ca | Sl_Cb | Sl_Cd =>
            if F.Log_Linear then
               return False;
            end if;
            V := (case Sl is
                    when Sl_Ca => F.A.Value,
                    when Sl_Cb => F.B.Value,
                    when others => F.D.Value);
         when Sl_Ca0 | Sl_Ca_Inf | Sl_Ck | Sl_Cp | Sl_Cb0 | Sl_Cb1 =>
            if not F.Log_Linear then
               return False;
            end if;
            V := (case Sl is
                    when Sl_Ca0 => F.A_0,
                    when Sl_Ca_Inf => F.A_Inf,
                    when Sl_Ck => F.K,
                    when Sl_Cp => F.P,
                    when Sl_Cb0 => F.B_0,
                    when others => F.B_1);
         when Sl_H0 => V := Pa.H0.Value;
         when Sl_Om0 => V := Pa.Om0.Value;
         when Sl_Ob_H2 => V := Pa.Ob_H2.Value;
         when Sl_Ns => V := Pa.N_S.Value;
         when Sl_Sigma8 => V := Pa.Sigma8.Value;
         when Sl_T_Cmb0 =>
            V := Pa.T_Cmb0;
            return Pa.Has_T_Cmb0;
         when Sl_N_Eff =>
            V := Pa.N_Eff;
            return Pa.Has_N_Eff;
         when Sl_Include_Radiation => V := B2f (S.Include_Radiation);
         when Sl_W0 => V := S.W0;
         when Sl_Wa => V := S.Wa;
         when Sl_Halo_Overdensity => V := S.Halo_Overdensity;
         when Sl_Halo_Reference =>
            V := Long_Float (Halo_Reference'Pos (S.Reference));
         when Sl_Cpivot => V := F.Pivot_Mass_Msun_Per_H;
         when Sl_Cscatter =>
            V := F.Scatter_Log10_C;
            return F.Has_Scatter;
         when Sl_Ma => V := Mu.A_Amp;
         when Sl_Mslope => V := Mu.A_Slope;
         when Sl_Mb => V := Mu.B_Scale;
         when Sl_Mc => V := Mu.C_Cut;
         when Sl_Mz0 => V := Mu.Z_Exponents (1);
         when Sl_Mz1 => V := Mu.Z_Exponents (2);
         when Sl_Mz2 => V := Mu.Z_Exponents (3);
         when Sl_Mz3 => V := Mu.Z_Exponents (4);
         when others => return False;
      end case;
      return True;
   end Value_Of;

   function Sd_Of
     (S : Cosmo_Settings; Sl : Slot; V : out Long_Float) return Boolean
   is
      Pa : P.Cosmology_Set renames S.Parameters;
      F  : H.Concentration_Relation renames S.Concentration;
      Co : H.Coefficient;
   begin
      V := 0.0;
      case Sl is
         when Sl_Ca | Sl_Cb | Sl_Cd =>
            if F.Log_Linear then
               return False;
            end if;
            Co := (case Sl is
                     when Sl_Ca => F.A,
                     when Sl_Cb => F.B,
                     when others => F.D);
            V := Co.Std_Dev;
            return Co.Has_Std_Dev;
         when Sl_H0 => V := Set_Sd (Pa.H0);
         when Sl_Om0 => V := Set_Sd (Pa.Om0);
         when Sl_Ob_H2 => V := Set_Sd (Pa.Ob_H2);
         when Sl_Ns => V := Set_Sd (Pa.N_S);
         when Sl_Sigma8 => V := Set_Sd (Pa.Sigma8);
         when Sl_T_Cmb0 =>
            V := S.T_Cmb0_Sd;
            return Pa.Has_T_Cmb0;
         when Sl_N_Eff =>
            V := S.N_Eff_Sd;
            return Pa.Has_N_Eff;
         when Sl_W0 => V := S.W0_Sd;
         when Sl_Wa => V := S.Wa_Sd;
         when others => return False;
      end case;
      return True;
   end Sd_Of;

   function With_Value (V : Long_Float) return P.Set_Number
   is ((Value => V, Err_Plus => 0.0, Err_Minus => 0.0));

   procedure Put_Coef (C : in out H.Coefficient; V : Long_Float) is
   begin
      C.Value := V;
      if C.Has_Std_Dev then
         C.Std_Dev := 0.0;
      end if;
   end Put_Coef;

   procedure Put_Value (S : in out Cosmo_Settings; Sl : Slot; V : Long_Float)
   is
      F  : H.Concentration_Relation renames S.Concentration;
      Mu : H.Multiplicity_Set renames S.Multiplicity_Function;
      Pa : P.Cosmology_Set renames S.Parameters;
   begin
      case Sl is
         when Sl_Ca => Put_Coef (F.A, V);
         when Sl_Cb => Put_Coef (F.B, V);
         when Sl_Cd => Put_Coef (F.D, V);
         when Sl_Ca0 => F.A_0 := V;
         when Sl_Ca_Inf => F.A_Inf := V;
         when Sl_Ck => F.K := V;
         when Sl_Cp => F.P := V;
         when Sl_Cb0 => F.B_0 := V;
         when Sl_Cb1 => F.B_1 := V;
         when Sl_H0 => Pa.H0 := With_Value (V);
         when Sl_Om0 => Pa.Om0 := With_Value (V);
         when Sl_Ob_H2 => Pa.Ob_H2 := With_Value (V);
         when Sl_Ns => Pa.N_S := With_Value (V);
         when Sl_Sigma8 => Pa.Sigma8 := With_Value (V);
         when Sl_T_Cmb0 =>
            Pa.T_Cmb0 := V;
            Pa.Has_T_Cmb0 := True;
            S.T_Cmb0_Sd := 0.0;
         when Sl_N_Eff =>
            Pa.N_Eff := V;
            Pa.Has_N_Eff := True;
            S.N_Eff_Sd := 0.0;
         when Sl_Include_Radiation => S.Include_Radiation := V /= 0.0;
         when Sl_W0 =>
            S.W0 := V;
            S.W0_Sd := 0.0;
         when Sl_Wa =>
            S.Wa := V;
            S.Wa_Sd := 0.0;
         when Sl_Halo_Overdensity => S.Halo_Overdensity := V;
         when Sl_Cpivot => F.Pivot_Mass_Msun_Per_H := V;
         when Sl_Cscatter =>
            F.Scatter_Log10_C := V;
            F.Has_Scatter := True;
         when Sl_Ma => Mu.A_Amp := V;
         when Sl_Mslope => Mu.A_Slope := V;
         when Sl_Mb => Mu.B_Scale := V;
         when Sl_Mc => Mu.C_Cut := V;
         when Sl_Mz0 => Mu.Z_Exponents (1) := V;
         when Sl_Mz1 => Mu.Z_Exponents (2) := V;
         when Sl_Mz2 => Mu.Z_Exponents (3) := V;
         when Sl_Mz3 => Mu.Z_Exponents (4) := V;
         when others => null;
      end case;
   end Put_Value;

   function Put_Sd
     (S : in out Cosmo_Settings; Sl : Slot; Sd : Long_Float)
      return Config_Kind
   is
      Pa : P.Cosmology_Set renames S.Parameters;
      F  : H.Concentration_Relation renames S.Concentration;
   begin
      case Sl is
         when Sl_Ca | Sl_Cb | Sl_Cd =>
            if F.Log_Linear then
               return Unknown_Key;
            end if;
            case Sl is
               when Sl_Ca =>
                  F.A.Std_Dev := Sd;
                  F.A.Has_Std_Dev := True;
               when Sl_Cb =>
                  F.B.Std_Dev := Sd;
                  F.B.Has_Std_Dev := True;
               when others =>
                  F.D.Std_Dev := Sd;
                  F.D.Has_Std_Dev := True;
            end case;
         when Sl_H0 => Pa.H0.Err_Plus := Sd; Pa.H0.Err_Minus := Sd;
         when Sl_Om0 => Pa.Om0.Err_Plus := Sd; Pa.Om0.Err_Minus := Sd;
         when Sl_Ob_H2 => Pa.Ob_H2.Err_Plus := Sd; Pa.Ob_H2.Err_Minus := Sd;
         when Sl_Ns => Pa.N_S.Err_Plus := Sd; Pa.N_S.Err_Minus := Sd;
         when Sl_Sigma8 =>
            Pa.Sigma8.Err_Plus := Sd;
            Pa.Sigma8.Err_Minus := Sd;
         when Sl_T_Cmb0 =>
            if not Pa.Has_T_Cmb0 then
               return Unknown_Key;
            end if;
            S.T_Cmb0_Sd := Sd;
         when Sl_N_Eff =>
            if not Pa.Has_N_Eff then
               return Unknown_Key;
            end if;
            S.N_Eff_Sd := Sd;
         when Sl_W0 => S.W0_Sd := Sd;
         when Sl_Wa => S.Wa_Sd := Sd;
         when others => return Unknown_Key;
      end case;
      return None;
   end Put_Sd;

   function Select_Named
     (S : in out Cosmo_Settings; Sl : Slot; Item : String) return Config_Kind
   is
   begin
      case Sl is
         when Sl_Parameters =>
            declare
               Set : P.Cosmology_Set;
               E   : constant Error := P.Cosmology_Set_By_Key (Item, Set);
            begin
               if E.Kind /= Ok then
                  return Unknown_Set;
               end if;
               S.Parameters := Set;
               S.T_Cmb0_Sd := 0.0;
               S.N_Eff_Sd := 0.0;
            end;
         when Sl_Halo_Reference =>
            if Item = "critical" then
               S.Reference := Reference_Critical;
            elsif Item = "mean" then
               S.Reference := Reference_Mean;
            elsif Item = "virial_bn98" then
               S.Reference := Reference_Bn98;
            else
               return Unknown_Set;
            end if;
         when Sl_Concentration =>
            declare
               R     : H.Concentration_Relation;
               Found : Boolean;
            begin
               H.Concentration_Relation_By_Key (Item, R, Found);
               if not Found then
                  return Unknown_Set;
               end if;
               S.Concentration := R;
            end;
         when others =>
            declare
               R     : H.Multiplicity_Set;
               Found : Boolean;
            begin
               H.Multiplicity_Set_By_Key (Item, R, Found);
               if not Found then
                  return Unknown_Set;
               end if;
               S.Multiplicity_Function := R;
            end;
      end case;
      return None;
   end Select_Named;

   function Finite (V : Long_Float) return Boolean
   is (V = V and then abs V <= Long_Float'Last);

   function Check_Range (Sl : Slot; V : Long_Float) return Config_Kind is
      Ok : Boolean;
   begin
      if not Finite (V) then
         return Bad_Number;
      end if;
      case Key_Range (Sl) is
         when R_Any     => Ok := True;
         when R_Pos     => Ok := V > 0.0;
         when R_Non_Neg => Ok := V >= 0.0;
         when R_Om0     => Ok := V > 0.0 and then V <= 1.0;
         when R_Flag    =>
            Ok := (V = 0.0 and then Long_Float'Copy_Sign (1.0, V) > 0.0)
              or else V = 1.0;
      end case;
      return (if Ok then None else Out_Of_Range);
   end Check_Range;

   function Apply_One
     (S     : in out Cosmo_Settings;
      Sl    : Slot;
      Is_Sd : Boolean;
      Val   : String) return Config_Kind
   is
      V : Long_Float;
      K : Config_Kind;
   begin
      if Is_Select (Sl) then
         return Select_Named (S, Sl, Val);
      end if;
      if not Parse_Num (Val, V) then
         return Bad_Number;
      end if;
      if not Accepts (S, Sl) then
         return Unknown_Key;
      end if;
      if Is_Sd then
         if V < 0.0 then
            return Negative_Std_Dev;
         end if;
         return Put_Sd (S, Sl, V);
      end if;
      K := Check_Range (Sl, V);
      if K /= None then
         return K;
      end if;
      Put_Value (S, Sl, V);
      return None;
   end Apply_One;

   ----------------------------------------------------------------
   --  Calls
   ----------------------------------------------------------------

   procedure Get
     (S     : Cosmo_Settings;
      Key   : String;
      Value : out Long_Float;
      Err   : out Config_Error)
   is
      Sl : Slot;
      Sd : Boolean;
      Ok : Boolean;
   begin
      Value := 0.0;
      Err := (others => <>);
      if not Lookup (Key, Sl, Sd) then
         Err := Err_Of (Unknown_Key);
         return;
      end if;
      if Sl in Sl_Parameters | Sl_Concentration | Sl_Multiplicity then
         Err := Err_Of (Not_Supported);
         return;
      end if;
      Ok := (if Sd then Sd_Of (S, Sl, Value) else Value_Of (S, Sl, Value));
      if not Ok then
         Value := 0.0;
         Err := Err_Of (Unknown_Key);
      end if;
   end Get;

   procedure Set
     (S     : in out Cosmo_Settings;
      Key   : String;
      Value : Long_Float;
      Err   : out Config_Error)
   is
      Sl : Slot;
      Sd : Boolean;
      W  : Cosmo_Settings := S;
      K  : Config_Kind;
   begin
      Err := (others => <>);
      if not Lookup (Key, Sl, Sd) then
         Err := Err_Of (Unknown_Key);
         return;
      end if;
      if Is_Select (Sl) then
         Err := Err_Of (Not_Supported);
         return;
      end if;
      if not Finite (Value) then
         Err := Err_Of (Bad_Number);
         return;
      end if;
      if not Accepts (W, Sl) then
         Err := Err_Of (Unknown_Key);
         return;
      end if;
      if Sd then
         if Value < 0.0 then
            Err := Err_Of (Negative_Std_Dev);
            return;
         end if;
         K := Put_Sd (W, Sl, Value);
      else
         K := Check_Range (Sl, Value);
         if K = None then
            Put_Value (W, Sl, Value);
         end if;
      end if;
      if K /= None then
         Err := Err_Of (K);
         return;
      end if;
      S := W;
   end Set;

   procedure Set_Fraction
     (S        : in out Cosmo_Settings;
      Key      : String;
      Num, Den : Long_Long_Integer;
      Err      : out Config_Error)
   is
      V  : Long_Float;
      Sl : Slot;
      Sd : Boolean;
   begin
      if Fraction (Num, Den, V) then
         Set (S, Key, V, Err);
      elsif not Lookup (Key, Sl, Sd) then
         Err := Err_Of (Unknown_Key);
      else
         Err := Err_Of (Bad_Number);
      end if;
   end Set_Fraction;

   procedure Set_Named
     (S : in out Cosmo_Settings; Key, Item : String; Err : out Config_Error)
   is
      Sl : Slot;
      Sd : Boolean;
      K  : Config_Kind;
      W  : Cosmo_Settings := S;
   begin
      Err := (others => <>);
      if not Lookup (Key, Sl, Sd) or else Sd or else not Is_Select (Sl) then
         Err := Err_Of (Unknown_Key);
         return;
      end if;
      K := Select_Named (W, Sl, Item);
      if K /= None then
         Err := Err_Of (K);
      else
         S := W;
      end if;
   end Set_Named;

   function Validate (S : Cosmo_Settings) return Config_Error is
      V, Sd : Long_Float;
      K     : Config_Kind;
   begin
      for Sl in Slot loop
         if not Is_Select (Sl) then
            if Value_Of (S, Sl, V) then
               K := Check_Range (Sl, V);
               if K /= None then
                  return Err_Of (K);
               end if;
            end if;
            if Sd_Of (S, Sl, Sd)
              and then (not Finite (Sd) or else Sd < 0.0)
            then
               return Err_Of (Negative_Std_Dev);
            end if;
         end if;
      end loop;
      return Err_Of (None);
   end Validate;

   function Name_Of (S : Cosmo_Settings; Sl : Slot; Item : out Boolean)
      return String
   is
   begin
      Item := True;
      case Sl is
         when Sl_Parameters     => return Trimmed (S.Parameters.Key);
         when Sl_Halo_Reference => return Name (S.Reference);
         when Sl_Concentration  => return Trimmed (S.Concentration.Key);
         when Sl_Multiplicity   =>
            return Trimmed (S.Multiplicity_Function.Key);
         when others =>
            Item := False;
            return "";
      end case;
   end Name_Of;

   function Starts (S, Prefix : String) return Boolean
   is (S'Length >= Prefix'Length
       and then S (S'First .. S'First + Prefix'Length - 1) = Prefix);

   function Cite_Key (S : Cosmo_Settings; Name : String) return String
   is (if Starts (Name, "parameters") then Trimmed (S.Parameters.Key)
       elsif Starts (Name, "concentration_relation")
       then Trimmed (S.Concentration.Key)
       elsif Starts (Name, "multiplicity_function")
       then Trimmed (S.Multiplicity_Function.Key)
       else "library_choice");

   procedure Apply_Text
     (S     : in out Cosmo_Settings;
      Text  : String;
      Env   : Boolean;
      Count : out Natural;
      Err   : out Config_Error)
   is
      use Entry_Vectors;
      Entries  : Vector;
      Scan_Err : Config_Error;
      Work     : Cosmo_Settings := S;
      Cnt      : Natural := 0;
      Ce       : Config_Error;
      Sl       : Slot;
      Sd       : Boolean;
      Phase_Of : Natural;
   begin
      Count := 0;
      Err := (others => <>);
      Scan (Text, Env, Entries, Scan_Err);
      --  Duplicate keys, in line order.
      for I in 1 .. Natural (Entries.Length) loop
         declare
            E : constant Entry_Rec := Entries (I);
         begin
            if not E.Header then
               declare
                  K : constant String := Full_Key (Text, E, Ce);
               begin
                  if Ce.Kind /= None then
                     Err := Ce;
                     return;
                  end if;
                  for J in 1 .. I - 1 loop
                     declare
                        Pe : constant Entry_Rec := Entries (J);
                        Ce2 : Config_Error;
                     begin
                        if not Pe.Header
                          and then Full_Key (Text, Pe, Ce2) = K
                          and then Ce2.Kind = None
                        then
                           Err := Err_Of (Duplicate_Key, E.Line, E.Ks, E.Ke);
                           return;
                        end if;
                     end;
                  end loop;
               end;
            end if;
         end;
      end loop;
      if Scan_Err.Kind /= None then
         Err := Scan_Err;
         return;
      end if;
      --  Phase 1: named sets; 2: values; 3: standard deviations.
      for Phase in 1 .. 3 loop
         for E of Entries loop
            if not E.Header then
               declare
                  Name : constant String := Full_Key (Text, E, Ce);
                  Kd   : Config_Kind;
               begin
                  if Ce.Kind /= None then
                     Err := Ce;
                     return;
                  end if;
                  if not Lookup (Name, Sl, Sd) then
                     Err := Err_Of (Unknown_Key, E.Line, E.Ks, E.Ke);
                     return;
                  end if;
                  Phase_Of := (if Is_Select (Sl) then 1
                               elsif Sd then 3 else 2);
                  if Phase_Of = Phase then
                     Kd :=
                       Apply_One
                         (Work, Sl, Sd, Text (Text'First + E.Vs
                                              .. Text'First + E.Ve - 1));
                     if Kd /= None then
                        if Kd = Unknown_Key then
                           Err := Err_Of (Kd, E.Line, E.Ks, E.Ke);
                        else
                           Err := Err_Of (Kd, E.Line, E.Vs, E.Ve);
                        end if;
                        return;
                     end if;
                     Cnt := Cnt + 1;
                  end if;
               end;
            end if;
         end loop;
      end loop;
      S := Work;
      Count := Cnt;
   end Apply_Text;

   procedure Apply_Yaml
     (S     : in out Cosmo_Settings;
      Text  : String;
      Count : out Natural;
      Err   : out Config_Error) is
   begin
      Apply_Text (S, Text, False, Count, Err);
   end Apply_Yaml;

   procedure Apply_Env_Text
     (S     : in out Cosmo_Settings;
      Text  : String;
      Count : out Natural;
      Err   : out Config_Error) is
   begin
      Apply_Text (S, Text, True, Count, Err);
   end Apply_Env_Text;

   procedure Apply_Env_Var
     (S       : in out Cosmo_Settings;
      Name    : String;
      Value   : String;
      Applied : out Boolean;
      Err     : out Config_Error)
   is
      Sl : Slot;
      Sd : Boolean;
      Ok : Boolean;
      W  : Cosmo_Settings := S;
      K  : Config_Kind;
   begin
      Applied := False;
      Err := (others => <>);
      if not Starts (Name, Env_Prefix) then
         return;
      end if;
      declare
         Key : constant String :=
           Env_Key (Name (Name'First + Env_Prefix'Length .. Name'Last), Ok);
      begin
         if not Ok or else not Lookup (Key, Sl, Sd) then
            Err := Err_Of (Unknown_Key);
            return;
         end if;
      end;
      K :=
        Apply_One
          (W, Sl, Sd, Ada.Strings.Fixed.Trim (Value, Ada.Strings.Both));
      if K /= None then
         Err := Err_Of (K);
         return;
      end if;
      S := W;
      Applied := True;
   end Apply_Env_Var;

   procedure From_Yaml
     (Text : String; S : out Cosmo_Settings; Err : out Config_Error)
   is
      Count : Natural;
   begin
      S := Default_Settings;
      Apply_Yaml (S, Text, Count, Err);
      if Err.Kind /= None then
         S := Default_Settings;
      end if;
   end From_Yaml;

   procedure From_Env_Text
     (Text : String; S : out Cosmo_Settings; Err : out Config_Error)
   is
      Count : Natural;
   begin
      S := Default_Settings;
      Apply_Env_Text (S, Text, Count, Err);
      if Err.Kind /= None then
         S := Default_Settings;
      end if;
   end From_Env_Text;

   function Yaml (S : Cosmo_Settings) return String is
      use Ada.Strings.Unbounded;
      Out_T : Unbounded_String := To_Unbounded_String ("cosmo:" & ASCII.LF);
      V, Sd : Long_Float;
      Pn, Qn : Long_Long_Integer;
      Item  : Boolean;
   begin
      for Sl in Slot loop
         declare
            Nm     : constant String := Key_Name (Sl);
            Cite   : constant String := Cite_Key (S, Nm);
            Dot    : constant Natural := Index_Of (Nm, '.');
            Bare   : constant String :=
              (if Dot > 0 then Nm (Dot + 1 .. Nm'Last) else Nm);
            Ind    : constant String := (if Dot > 0 then "    " else "  ");
            Chosen : constant String := Name_Of (S, Sl, Item);
            Has    : Boolean;
            Has_Sdv : Boolean;
            Exact  : Boolean;
         begin
            if Item then
               if Is_Select (Sl) and then Sl /= Sl_Halo_Reference then
                  Append (Out_T, "  " & Nm & ":   # " & Cite & ASCII.LF);
                  Append
                    (Out_T, "    set: " & Chosen & "   # " & Cite & ASCII.LF);
               else
                  Append
                    (Out_T,
                     "  " & Nm & ": " & Chosen & "   # " & Cite & ASCII.LF);
               end if;
            elsif Accepts (S, Sl) then
               Has := Value_Of (S, Sl, V);
               if Has then
                  Has_Sdv := Sd_Of (S, Sl, Sd);
                  Exact :=
                    not Has_Sdv or else Sd = 0.0 or else not Has_Sd (Sl);
                  if Exact and then Fraction_Text (V, Pn, Qn) then
                     Append
                       (Out_T,
                        Ind & Bare & ": " & Img (Pn) & "/" & Img (Qn)
                        & "   # " & Cite & ASCII.LF);
                  else
                     Append
                       (Out_T,
                        Ind & Bare & ": " & Fmt (V) & "   # " & Cite
                        & ASCII.LF);
                  end if;
                  if Has_Sdv and then Sd /= 0.0 and then Has_Sd (Sl) then
                     Append
                       (Out_T,
                        Ind & Bare & "_sd: " & Fmt (Sd) & "   # " & Cite
                        & ASCII.LF);
                  end if;
               end if;
            end if;
         end;
      end loop;
      return To_String (Out_T);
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

   procedure Settings_From_File
     (Name   : String;
      S      : out Cosmo_Settings;
      Status : out File_Status;
      Err    : out Config_Error)
   is
      use Ada.Streams;
      F : Stream_IO.File_Type;
   begin
      S := Default_Settings;
      Err := (others => <>);
      Status := File_Unreadable;
      declare
         Size : constant Natural := Natural (Ada.Directories.Size (Name));
         Text : String (1 .. Size);
      begin
         Stream_IO.Open (F, Stream_IO.In_File, Name);
         String'Read (Stream_IO.Stream (F), Text);
         Stream_IO.Close (F);
         From_Yaml (Text, S, Err);
         Status := (if Err.Kind = None then File_Read else File_Bad_Config);
      end;
   exception
      when others =>
         if Stream_IO.Is_Open (F) then
            Stream_IO.Close (F);
         end if;
         S := Default_Settings;
         Status := File_Unreadable;
   end Settings_From_File;

   Env_Target : Cosmo_Settings;
   Env_Err    : Config_Error;

   procedure Env_Item (Name, Value : String) is
      Applied : Boolean;
      Err     : Config_Error;
   begin
      if Env_Err.Kind = None then
         Apply_Env_Var (Env_Target, Name, Value, Applied, Err);
         Env_Err := Err;
      end if;
   end Env_Item;

   procedure Settings_From_Env
     (S : out Cosmo_Settings; Err : out Config_Error) is
   begin
      Env_Target := Default_Settings;
      Env_Err := (others => <>);
      Ada.Environment_Variables.Iterate (Env_Item'Access);
      Err := Env_Err;
      S := (if Err.Kind = None then Env_Target else Default_Settings);
   end Settings_From_Env;

   ----------------------------------------------------------------
   --  The model and the _With functions
   ----------------------------------------------------------------

   function Settings_Cosmology (S : Cosmo_Settings) return M.Model_Result is
      Rad   : Radiation := Radiation_None;
      Found : Boolean;
      De    : Dark_Energy;
   begin
      if S.Include_Radiation then
         P.Set_Radiation (S.Parameters, Rad, Found);
         if not Found then
            return
              (Ok  => False,
               Err =>
                 No_Value_Error
                   ("the set has no t_cmb0 or n_eff: set both, or "
                    & "include_radiation: 0"));
         end if;
      end if;
      if S.Wa = 0.0 then
         De :=
           (if S.W0 = -1.0 then (Kind => Lambda)
            else (Kind => Constant_W, W => Real (S.W0)));
      else
         De := (Kind => W0_Wa, W0 => Real (S.W0), Wa => Real (S.Wa));
      end if;
      return
        M.Create
          (Real (S.Parameters.H0.Value),
           Real (S.Parameters.Om0.Value),
           0.0,
           De,
           Rad,
           True);
   end Settings_Cosmology;

   function Failed (E : Error) return Result
   is ((Ok => False, Err => E));

   function Comoving_Distance_With
     (S : Cosmo_Settings; Z : Real) return Result
   is
      C : constant M.Model_Result := Settings_Cosmology (S);
   begin
      return (if C.Ok then Ds.Comoving_Distance (C.Value, Z)
              else Failed (C.Err));
   end Comoving_Distance_With;

   function Luminosity_Distance_With
     (S : Cosmo_Settings; Z : Real) return Result
   is
      C : constant M.Model_Result := Settings_Cosmology (S);
   begin
      return (if C.Ok then Ds.Luminosity_Distance (C.Value, Z)
              else Failed (C.Err));
   end Luminosity_Distance_With;

   function Angular_Diameter_Distance_With
     (S : Cosmo_Settings; Z : Real) return Result
   is
      C : constant M.Model_Result := Settings_Cosmology (S);
   begin
      return (if C.Ok then Ds.Angular_Diameter_Distance (C.Value, Z)
              else Failed (C.Err));
   end Angular_Diameter_Distance_With;

   function Lookback_Time_With (S : Cosmo_Settings; Z : Real) return Result
   is
      C : constant M.Model_Result := Settings_Cosmology (S);
   begin
      return (if C.Ok then Tm.Lookback_Time (C.Value, Z) else Failed (C.Err));
   end Lookback_Time_With;

   function Age_With (S : Cosmo_Settings; Z : Real) return Result
   is
      C : constant M.Model_Result := Settings_Cosmology (S);
   begin
      return (if C.Ok then Tm.Age (C.Value, Z) else Failed (C.Err));
   end Age_With;

   function Proper_Kpc_Per_Arcsec_With
     (S : Cosmo_Settings; Z : Real) return Result
   is
      C : constant M.Model_Result := Settings_Cosmology (S);
   begin
      return (if C.Ok then P.Proper_Kpc_Per_Arcsec (C.Value, Z)
              else Failed (C.Err));
   end Proper_Kpc_Per_Arcsec_With;

   function Luminosity_Erg_S_With
     (S : Cosmo_Settings; Z, Flux_Erg_S_Cm2 : Real) return Result
   is
      C : constant M.Model_Result := Settings_Cosmology (S);
   begin
      return (if C.Ok then P.Luminosity_Erg_S (C.Value, Z, Flux_Erg_S_Cm2)
              else Failed (C.Err));
   end Luminosity_Erg_S_With;

   function Overdensity
     (S : Cosmo_Settings; C : Cosmology; Z : Real) return Result is
   begin
      case S.Reference is
         when Reference_Mean =>
            declare
               Om : constant Result := Dn.Omega_Matter (C, Z);
            begin
               if not Om.Ok then
                  return Om;
               end if;
               return Value (Real (S.Halo_Overdensity) * Om.Value);
            end;
         when Reference_Bn98 =>
            return H.Virial_Overdensity_Bn98 (C, Z);
         when Reference_Critical =>
            return Value (Real (S.Halo_Overdensity));
      end case;
   end Overdensity;

   function Halo_Radius_Kpc_With
     (S : Cosmo_Settings; Z, Mass_Msun : Real) return Result
   is
      C : constant M.Model_Result := Settings_Cosmology (S);
   begin
      if not C.Ok then
         return Failed (C.Err);
      end if;
      declare
         D : constant Result := Overdensity (S, C.Value, Z);
      begin
         if not D.Ok then
            return D;
         end if;
         return H.Halo_Radius_Kpc (C.Value, Z, Mass_Msun, D.Value);
      end;
   end Halo_Radius_Kpc_With;

   function Halo_Mass_Msun_With
     (S : Cosmo_Settings; Z, Radius_Kpc : Real) return Result
   is
      C : constant M.Model_Result := Settings_Cosmology (S);
   begin
      if not C.Ok then
         return Failed (C.Err);
      end if;
      declare
         D : constant Result := Overdensity (S, C.Value, Z);
      begin
         if not D.Ok then
            return D;
         end if;
         return H.Halo_Mass_Msun (C.Value, Z, Radius_Kpc, D.Value);
      end;
   end Halo_Mass_Msun_With;

   function Halo_Concentration_With
     (S : Cosmo_Settings; Mass_Msun, Z : Real) return Result
   is
      C    : constant M.Model_Result := Settings_Cosmology (S);
      Def  : constant H.Halo_Definition := S.Concentration.Definition;
      Same : Boolean := False;
   begin
      if not C.Ok then
         return Failed (C.Err);
      end if;
      case Def.Kind is
         when H.Critical =>
            Same := S.Reference = Reference_Critical
              and then Def.Multiple = S.Halo_Overdensity;
         when H.Mean =>
            Same := S.Reference = Reference_Mean
              and then Def.Multiple = S.Halo_Overdensity;
         when H.Virial_Bn98 =>
            Same := S.Reference = Reference_Bn98;
      end case;
      if not Same then
         return
           Failed
             (Invalid_Input_Error
                ("concentration_relation",
                 "its definition differs from halo_overdensity "
                 & "and halo_reference"));
      end if;
      return
        H.Halo_Concentration
          (S.Concentration, Mass_Msun * Real (S.Parameters.H0.Value) / 100.0,
           Z);
   end Halo_Concentration_With;

   function Halo_Multiplicity_With
     (S : Cosmo_Settings; Sigma, Z : Real) return Result
   is (H.Halo_Multiplicity (S.Multiplicity_Function, Sigma, Z));
end Ricemath_Cosmo.Settings;
