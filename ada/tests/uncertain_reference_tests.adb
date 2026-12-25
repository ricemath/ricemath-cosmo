with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Cosmo;
with Ricemath_Cosmo.Density;
with Ricemath_Cosmo.Model;
with Ricemath_Cosmo.Uncertain;
with Ricemath_Cosmo.Uncertain_Density;
with Ricemath_Cosmo.Uncertain_Distance;
with Ricemath_Cosmo.Hubble;
with Ricemath_Cosmo.Distance;
with Ricemath_Cosmo.Time;

procedure Uncertain_Reference_Tests is
   use AUnit.Assertions;
   use Ricemath_Cosmo;
   package M is new Ricemath_Cosmo.Model (Long_Float);
   package U is new Ricemath_Cosmo.Uncertain (M);
   package UD is new Ricemath_Cosmo.Uncertain_Density (M, U);
   package UX is new Ricemath_Cosmo.Uncertain_Distance (M, U, UD);
   package D is new Ricemath_Cosmo.Density (M);
   package Hb is new Ricemath_Cosmo.Hubble (M);
   package Ds is new Ricemath_Cosmo.Distance (M);
   package Tm is new Ricemath_Cosmo.Time (M);
   use M;
   use M.Types;
   use U;

   type Fields is array (1 .. 28) of Unbounded_String;

   function Num (S : String) return Long_Float is
     (if S'Length > 0 and then S (S'First) = '.'
      then Long_Float'Value ("0" & S)
      elsif S'Length > 1 and then S (S'First .. S'First + 1) = "-."
      then Long_Float'Value ("-0" & S (S'First + 1 .. S'Last))
      else Long_Float'Value (S));

   function Split (Line : String) return Fields is
      F     : Fields;
      N     : Natural := 1;
      Start : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            F (N) := To_Unbounded_String (Line (Start .. I - 1));
            N := N + 1;
            Start := I + 1;
         end if;
      end loop;
      F (N) := To_Unbounded_String (Line (Start .. Line'Last));
      Assert (N = 28, "28 fields");
      return F;
   end Split;

   function Close (A, B : Long_Float) return Boolean
   is (abs (A - B) <= 1.0e-9 * abs (B) + 1.0e-14);

   Tested : Natural := 0;
   File   : Ada.Text_IO.File_Type;
begin
   --  Given the reference rows of the density functions, when each
   --  measured overload runs, then value bits, gradient and deviation agree.
   Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "../tests/data/uncertain_reference.tsv");
   while not Ada.Text_IO.End_Of_File (File) loop
      declare
         Line : constant String := Ada.Text_IO.Get_Line (File);
      begin
         if Line'Length > 0 and then Line (Line'First) /= '#' then
            declare
               F     : constant Fields := Split (Line);
               Name  : constant String := To_String (F (3));
               Kind  : constant String := To_String (F (2));
               V     : array (1 .. 8) of Long_Float;
               S     : array (1 .. 8) of Long_Float;
               Gr    : array (1 .. 8) of Long_Float;
               Dk    : Dark_Energy;
               Mr    : Model_Result;
               Z     : Measured;
               R     : Measured_Result;
               P     : Result;
               Known : Boolean := True;
            begin
               for I in 1 .. 8 loop
                  V (I) := Num (To_String (F (3 + I)));
                  S (I) := Num (To_String (F (11 + I)));
                  Gr (I) := Num (To_String (F (19 + I)));
               end loop;
               Dk :=
                 (if Kind = "lambda"
                  then (Kind => Lambda)
                  elsif Kind = "constant"
                  then (Kind => Constant_W, W => V (6))
                  else (Kind => W0_Wa, W0 => V (6), Wa => V (7)));
               Mr :=
                 Create
                   (V (1), V (2), V (3), Dk, (T_Cmb0 => V (4), N_Eff => V (5)),
                    To_String (F (1)) = "1");
               Assert (Mr.Ok, "model " & Name);
               Z := (Value => V (8), Std_Dev => S (8));
               if Name = "omega_matter" then
                  R := UD.Omega_Matter (Mr.Value, Z);
                  P := D.Omega_Matter (Mr.Value, V (8));
               elsif Name = "omega_dark_energy" then
                  R := UD.Omega_Dark_Energy (Mr.Value, Z);
                  P := D.Omega_Dark_Energy (Mr.Value, V (8));
               elsif Name = "omega_photon" then
                  R := UD.Omega_Photon (Mr.Value, Z);
                  P := D.Omega_Photon (Mr.Value, V (8));
               elsif Name = "omega_neutrino" then
                  R := UD.Omega_Neutrino (Mr.Value, Z);
                  P := D.Omega_Neutrino (Mr.Value, V (8));
               elsif Name = "omega_curvature" then
                  R := UD.Omega_Curvature (Mr.Value, Z);
                  P := D.Omega_Curvature (Mr.Value, V (8));
               elsif Name = "critical_density" then
                  R := UD.Critical_Density (Mr.Value, Z);
                  P := D.Critical_Density (Mr.Value, V (8));
               elsif Name = "dark_energy_density_scale" then
                  R := UD.Dark_Energy_Density_Scale (Mr.Value, Z);
                  P := D.Dark_Energy_Density_Scale (Mr.Value, V (8));
               elsif Name = "e_function" then
                  R := UX.E_Function (Mr.Value, Z);
                  P := Hb.E_Function (Mr.Value, V (8));
               elsif Name = "inv_e_function" then
                  R := UX.Inv_E_Function (Mr.Value, Z);
                  P := Hb.Inv_E_Function (Mr.Value, V (8));
               elsif Name = "hubble_parameter" then
                  R := UX.Hubble_Parameter (Mr.Value, Z);
                  P := Hb.Hubble_Parameter (Mr.Value, V (8));
               elsif Name = "comoving_distance" then
                  R := UX.Comoving_Distance (Mr.Value, Z);
                  P := Ds.Comoving_Distance (Mr.Value, V (8));
               elsif Name = "luminosity_distance" then
                  R := UX.Luminosity_Distance (Mr.Value, Z);
                  P := Ds.Luminosity_Distance (Mr.Value, V (8));
               elsif Name = "angular_diameter_distance" then
                  R := UX.Angular_Diameter_Distance (Mr.Value, Z);
                  P := Ds.Angular_Diameter_Distance (Mr.Value, V (8));
               elsif Name = "transverse_comoving_distance" then
                  R := UX.Transverse_Comoving_Distance (Mr.Value, Z);
                  P := Ds.Transverse_Comoving_Distance (Mr.Value, V (8));
               elsif Name = "lookback_time" then
                  R := UX.Lookback_Time (Mr.Value, Z);
                  P := Tm.Lookback_Time (Mr.Value, V (8));
               elsif Name = "age" then
                  R := UX.Age (Mr.Value, Z);
                  P := Tm.Age (Mr.Value, V (8));
               else
                  Known := False;
               end if;
               if Known then
                  Tested := Tested + 1;
                  Assert (R.Ok and then P.Ok, "ok " & Name);
                  Assert (R.Out_Put.Val = P.Value, "same bits " & Name);
                  Assert (Close (R.Out_Put.Grad (1), Gr (8)), "gradient " & Name);
                  Assert
                    (Close (R.Out_Put.Std_Dev, abs (Gr (8)) * S (8)),
                     "std_dev " & Name);
                  --  A correlation with an exact second input changes nothing.
                  declare
                     Rho : Correlation := Identity;
                     R2  : Measured_Result;
                  begin
                     Rho (1, 2) := 0.5;
                     Rho (2, 1) := 0.5;
                     R2 := UD.Omega_Matter (Mr.Value, Z, Rho);
                     Assert (R2.Ok, "correlated call");
                  end;
               end if;
            end;
         end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   Assert (Tested >= 45, "fifteen functions in three model kinds");
   --  Given an invalid z or std_dev, when a form runs, then the plain error is kept.
   declare
      Mr : constant Model_Result :=
        Create (70.0, 0.3, 0.7, (Kind => Lambda), Radiation_None, True);
      R  : Measured_Result;
   begin
      R := UD.Omega_Matter (Mr.Value, (Value => -1.0, Std_Dev => 0.1));
      Assert (not R.Ok, "z -1");
      R := UD.Critical_Density (Mr.Value, (Value => 1.0, Std_Dev => -0.1));
      Assert (not R.Ok, "negative std_dev");
      --  A two-standard-deviation interval below z = 0 gives near_limit.
      R := UD.Omega_Dark_Energy (Mr.Value, (Value => 0.05, Std_Dev => 0.1));
      Assert
        (R.Ok and then Image (R.Out_Put) = "near_limit: z", "near_limit");
      Assert (R.Out_Put.Val = D.Omega_Dark_Energy (Mr.Value, 0.05).Value, "bits");
      --  Distance forms: near_limit, plain errors, and correlation with an
      --  exact second input leaves the deviation unchanged.
      R := UX.Luminosity_Distance (Mr.Value, (Value => 0.05, Std_Dev => 0.1));
      Assert
        (R.Ok and then Image (R.Out_Put) = "near_limit: z", "dist near_limit");
      R := UX.Age (Mr.Value, (Value => -1.0, Std_Dev => 0.1));
      Assert (not R.Ok, "age z -1");
      R := UX.Comoving_Distance (Mr.Value, (Value => 1.0, Std_Dev => -0.1));
      Assert (not R.Ok, "dist negative std_dev");
      declare
         Rho : Correlation := Identity;
         A   : constant Measured_Result :=
           UX.Hubble_Parameter (Mr.Value, (Value => 1.0, Std_Dev => 0.1));
         B   : Measured_Result;
      begin
         Rho (1, 2) := 0.5;
         Rho (2, 1) := 0.5;
         B := UX.Hubble_Parameter (Mr.Value, (Value => 1.0, Std_Dev => 0.1), Rho);
         Assert (A.Ok and then B.Ok, "correlated ok");
         Assert (A.Out_Put.Std_Dev = B.Out_Put.Std_Dev, "exact 2nd input");
      end;
   end;
   --  Closed model: transverse distance gradient uses cos, plain errors kept.
   declare
      Mr : constant Model_Result :=
        Create (70.0, 0.5, 0.7, (Kind => Lambda), Radiation_None, False);
      Z0 : constant Long_Float := 0.5;
      H  : constant Long_Float := 1.0e-6;
      Rp : constant Result := Ds.Transverse_Comoving_Distance (Mr.Value, Z0 + H);
      Rm : constant Result := Ds.Transverse_Comoving_Distance (Mr.Value, Z0 - H);
      R  : constant Measured_Result :=
        UX.Transverse_Comoving_Distance (Mr.Value, (Value => Z0, Std_Dev => 0.01));
   begin
      Assert (Mr.Ok and then R.Ok and then Rp.Ok and then Rm.Ok, "closed ok");
      Assert
        (Close (R.Out_Put.Grad (1), (Rp.Value - Rm.Value) / (2.0 * H))
         or else abs (R.Out_Put.Grad (1) - (Rp.Value - Rm.Value) / (2.0 * H))
                 < 1.0e-5 * abs (R.Out_Put.Grad (1)),
         "closed gradient by central difference");
   end;
end Uncertain_Reference_Tests;
