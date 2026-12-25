with AUnit.Assertions;
with Ricemath_Cosmo;
with Ricemath_Cosmo.Model;
with Ricemath_Cosmo.Uncertain;
with Ricemath_Cosmo.Uncertain_Density;

procedure Measured_Tests is
   use AUnit.Assertions;
   use Ricemath_Cosmo;
   package M is new Ricemath_Cosmo.Model (Long_Float);
   package U is new Ricemath_Cosmo.Uncertain (M);
   package UD is new Ricemath_Cosmo.Uncertain_Density (M, U);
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
   function Id (X : Long_Float) return Long_Float is (X);
   Inf    : constant Long_Float := Long_Float'Last * Id (2.0);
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
end Measured_Tests;
