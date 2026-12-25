with AUnit.Assertions;
with Ricemath_Cosmo;
with Ricemath_Cosmo.Model;
with Ricemath_Cosmo.Uncertain;
with Ricemath_Cosmo.Uncertain_Density;
with Ricemath_Cosmo.Uncertain_Spectrum;
with Ricemath_Cosmo.Density;

procedure Measured_Tests is
   use AUnit.Assertions;
   use Ricemath_Cosmo;
   package M is new Ricemath_Cosmo.Model (Long_Float);
   package U is new Ricemath_Cosmo.Uncertain (M);
   package UD is new Ricemath_Cosmo.Uncertain_Density (M, U);
   package US is new Ricemath_Cosmo.Uncertain_Spectrum (M, U);
   package Dn is new Ricemath_Cosmo.Density (M);
   use M;
   use U;
   use UD;
   Mr     : constant Model_Result :=
     Create
       (70.0, 0.3, 0.7, (Kind => W0_Wa, W0 => -0.9, Wa => 0.3),
        M.Types.Radiation_None, True);
   C      : constant Cosmology := Mr.Value;
   R      : Measured_Result;
   G, S   : Gradient := [others => 0.0];
   O      : Output;
   Raised : Boolean := False;
   Z      : constant Measured := (Value => 1.0, Std_Dev => 0.1);
   Zl     : constant Measured := (Value => 0.5, Std_Dev => 0.05);
begin
   Assert (Mr.Ok, "model");
   --  Given a measured z, when W runs, then value, gradient and deviation agree.
   R := Dark_Energy_W (C, Z);
   Assert (R.Ok, "ok");
   Assert (R.Out_Put.Val = -0.9 + 0.3 * 0.5, "nominal bits");
   Assert (abs (R.Out_Put.Grad (1) - 0.075) < 1.0e-15, "gradient");
   Assert (abs (R.Out_Put.Std_Dev - 0.0075) < 1.0e-15, "std_dev");
   Assert (Image (R.Out_Put) = "", "no note");
   R := Dark_Energy_W (C, (1.0, 0.0));
   Assert (R.Out_Put.Std_Dev = 0.0, "exact");
   --  Invalid deviations name std_dev; a nominal error names the input.
   R := Dark_Energy_W (C, (1.0, -1.0));
   Assert
     (not R.Ok and then R.Err.Name_Text (1 .. R.Err.Name_Last) = "std_dev",
      "negative");
   --  A huge but finite std_dev is accepted.
   R := Dark_Energy_W (C, (1.0, Long_Float'Last));
   Assert (R.Ok, "finite");
   R := Dark_Energy_W (C, (-1.0, 0.1));
   Assert
     (not R.Ok and then R.Err.Name_Text (1 .. R.Err.Name_Last) = "z", "z");
   --  The interval of two deviations leaves z >= 0: success with a note.
   R := Dark_Energy_W (C, (0.05, 0.1));
   Assert (R.Ok and then Image (R.Out_Put) = "near_limit: z", "near_limit");
   --  Correlated variance with a full gradient.
   G (1) := 1.0;
   G (2) := 1.0;
   S (1) := 1.0;
   S (2) := 1.0;
   Assert (abs (Propagate (G, S) - 1.414_213_562_373_095_1) < 1.0e-15, "identity");
   declare
      Rho : Correlation := Identity;
   begin
      Rho (1, 2) := 1.0;
      Rho (2, 1) := 1.0;
      Assert (abs (Propagate (G, S, Rho) - 2.0) < 1.0e-15, "full correlation");
   end;
   --  Corner: s <= 0.01 u scales the gradient and reports u + s.
   O := Corner (1.0, G, 1.0, 0.005, "z");
   Assert (O.Note = Near_Limit and then O.Std_Dev = 1.005, "corner");
   Assert (abs (O.Grad (1) - 1.005) < 1.0e-15, "scaled gradient");
   --  Jump: s > 0.01 u is unavailable and Value raises.
   O := Corner (1.0, G, 1.0, 0.5, "z");
   Assert (O.Note = Unavailable, "jump");
   begin
      Assert (Value (O) = 1.0, "unreachable");
   exception
      when Value_Unavailable =>
         Raised := True;
   end;
   Assert (Raised, "binding exception");
   Assert (Image (O) = "unavailable: z", "image");
   --  Given a flat Lambda model, when the spectrum forms run, then each gradient agrees
   --  with a wider central difference of the plain function and the deviation follows.
   declare
      Lm : constant Model_Result :=
        Create (70.0, 0.3, 0.7, (Kind => Lambda), M.Types.Radiation_None, True);
      L  : constant Cosmology := Lm.Value;
      H  : constant Long_Float := 1.0e-3;
      A  : constant M.Types.Result := Dn.Growth_Factor (L, 0.5 + H);
      B  : constant M.Types.Result := Dn.Growth_Factor (L, 0.5 - H);
      Q  : constant Measured_Result := US.Growth_Factor (L, Zl);
      T  : Measured_Result;
      Km : constant Measured := (Value => 0.1, Std_Dev => 0.01);
      Mm : constant Measured := (Value => 0.3, Std_Dev => 0.01);
      Bm : constant Measured := (Value => 0.05, Std_Dev => 0.002);
      Hm : constant Measured := (Value => 0.7, Std_Dev => 0.02);
      Tc : constant Measured := (Value => 2.725, Std_Dev => 0.001);
      Ex : constant Measured := (Value => 0.0, Std_Dev => 0.0);
   begin
      Assert (Lm.Ok and then A.Ok and then B.Ok and then Q.Ok, "spectrum setup");
      Assert
        (abs (Q.Out_Put.Grad (1) - (A.Value - B.Value) / (2.0 * H)) < 1.0e-5,
         "growth gradient");
      Assert (abs (Q.Out_Put.Std_Dev - 0.05 * abs Q.Out_Put.Grad (1)) < 1.0e-12, "growth std");
      Assert (US.Growth_Rate (L, Zl).Ok, "growth rate");
      declare
         Rm : constant Model_Result :=
           Create
             (70.0, 0.3, 0.7, (Kind => Lambda), (2.725, 3.046), False);
         Sh : constant Measured_Result :=
           US.Sound_Horizon (Rm.Value, Bm, (Value => 1000.0, Std_Dev => 10.0));
      begin
         Assert (Rm.Ok and then Sh.Ok, "sound horizon");
         Assert (Sh.Out_Put.Grad (2) < 0.0, "sound horizon falls with z");
      end;
      T := US.Transfer_Eh98 (Km, Mm, Bm, Hm, Tc);
      Assert (T.Ok and then T.Out_Put.Std_Dev > 0.0, "transfer");
      Assert (T.Out_Put.Grad (1) < 0.0, "transfer falls with k");
      Assert (US.Transfer_Eh98_Nowiggle (Km, Mm, Bm, Hm, Tc).Ok, "nowiggle");
      --  A correlation of 1 between k and omega_m changes the deviation.
      declare
         Rc : Correlation := Identity;
      begin
         Rc (1, 2) := 1.0;
         Rc (2, 1) := 1.0;
         Assert
           (US.Transfer_Eh98 (Km, Mm, Bm, Hm, Tc, Rc).Out_Put.Std_Dev
            /= T.Out_Put.Std_Dev,
            "correlated");
      end;
      --  Near limit: the interval of omega_b reaches omega_m.
      T := US.Transfer_Eh98 (Km, Mm, (Value => 0.29, Std_Dev => 0.01), Hm, Tc);
      Assert ((not T.Ok) or else T.Out_Put.Note = Near_Limit, "near limit or error");
      T := US.Power_Spectrum_Eh98 (L, Km, Zl, (0.96, 0.01), (1.0, 0.1), Bm, Tc);
      Assert (T.Ok and then T.Out_Put.Std_Dev > 0.0, "power spectrum");
      T := US.Sigma8_From_Amplitude (L, (0.96, 0.01), (1.0, 0.1), Bm, Tc);
      Assert (T.Ok and then T.Out_Put.Grad (2) > 0.0, "sigma8");
      T := US.Amplitude_From_Sigma8 (L, (0.96, 0.01), (0.8, 0.02), Bm, Tc);
      Assert (T.Ok and then T.Out_Put.Grad (2) > 0.0, "amplitude");
      T := US.Growth_Factor (L, (0.5, -1.0));
      Assert (not T.Ok, "bad std_dev");
      Assert (US.Growth_Factor (L, Ex).Out_Put.Std_Dev = 0.0, "exact");
   end;
end Measured_Tests;
