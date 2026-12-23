package body Ricemath_Cosmo.Recombination
  with SPARK_Mode => Off --  Floating point fits.
is
   use M.Ops;

   function Check_Densities (Wb, Wm : Real; Matter_Max : Real) return Error is
   begin
      if not Is_Finite (Wb) or else Wb < 0.0025 or else Wb > 0.25 then
         return
           Invalid_Input_Error
             ("baryon_h2", "must be finite and in [0.0025, 0.25]");
      elsif not Is_Finite (Wm) or else Wm < 0.025 or else Wm > Matter_Max
      then
         return
           Invalid_Input_Error
             ("matter_h2",
              "must be finite and within the fit's documented matter range");
      elsif Wb > Wm then
         return
           Invalid_Input_Error
             ("baryon_h2",
              "baryon density must not exceed total matter density");
      end if;
      return (Kind => Ok);
   end Check_Densities;

   function Recombination_Redshift_Hs96
     (Baryon_H2, Matter_H2 : Real) return Result
   is
      E  : constant Error := Check_Densities (Baryon_H2, Matter_H2, 0.64);
      G1 : Real;
      G2 : Real;
   begin
      if E.Kind /= Ok then
         return (False, E);
      end if;
      G1 :=
        0.0783
        * Powf (Baryon_H2, -0.238)
        / (1.0 + 39.5 * Powf (Baryon_H2, 0.763));
      G2 := 0.560 / (1.0 + 21.1 * Powf (Baryon_H2, 1.81));
      return
        M.Value
          (1048.0
           * (1.0 + 0.00124 * Powf (Baryon_H2, -0.738))
           * (1.0 + G1 * Powf (Matter_H2, G2)));
   end Recombination_Redshift_Hs96;

   function Drag_Redshift_Eh98 (Baryon_H2, Matter_H2 : Real) return Result is
      E  : constant Error := Check_Densities (Baryon_H2, Matter_H2, 0.25);
      B1 : Real;
      B2 : Real;
   begin
      if E.Kind /= Ok then
         return (False, E);
      end if;
      B1 :=
        0.313
        * Powf (Matter_H2, -0.419)
        * (1.0 + 0.607 * Powf (Matter_H2, 0.674));
      B2 := 0.238 * Powf (Matter_H2, 0.223);
      return
        M.Value
          (1291.0
           * Powf (Matter_H2, 0.251)
           / (1.0 + 0.659 * Powf (Matter_H2, 0.828))
           * (1.0 + B1 * Powf (Baryon_H2, B2)));
   end Drag_Redshift_Eh98;
end Ricemath_Cosmo.Recombination;
