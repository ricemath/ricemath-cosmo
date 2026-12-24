package body Ricemath_Cosmo.Uncertain_Density
  with SPARK_Mode => Off --  Floating point density formulas.
is
   function Dark_Energy_W
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is
      Err : Error := Check ("z", Z.Value);
      D   : constant Dark_Energy := De (C);
      G, S : Gradient := [others => 0.0];
      W   : Real;
   begin
      if Err.Kind = Ok then
         Err := Check_Std_Dev (Z.Std_Dev);
      end if;
      if Err.Kind /= Ok then
         return (False, Err);
      end if;
      S (1) := Z.Std_Dev;
      case D.Kind is
         when Lambda     =>
            W := -1.0;

         when Constant_W =>
            W := D.W;

         when W0_Wa      =>
            W := D.W0 + D.Wa * (Z.Value / (1.0 + Z.Value));
            G (1) := D.Wa / ((1.0 + Z.Value) * (1.0 + Z.Value));
      end case;
      return
        (True,
         Make (W, G, S, R, Z, 0.0, Real'Last, "z"));
   end Dark_Energy_W;
end Ricemath_Cosmo.Uncertain_Density;
