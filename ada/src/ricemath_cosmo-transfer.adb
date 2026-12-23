with Ada.Numerics;

package body Ricemath_Cosmo.Transfer
  with SPARK_Mode => Off --  Floating point fits.
is
   use M.Ops;
   E_Const : constant Real := Real (Long_Float'(Ada.Numerics.e));

   function Check_All
     (K, Omega_M, Omega_B, H, T_Cmb : Real; Allow_Zero : Boolean) return Error
   is
      Items : constant array (1 .. 5) of Error :=
        [M.Check ("k", K),
         M.Check ("omega_m", Omega_M, True),
         M.Check ("omega_b", Omega_B, not Allow_Zero),
         (if Omega_B > Omega_M
          then Invalid_Input_Error ("omega_b", "must not exceed omega_m")
          else (Kind => Ok)),
         M.Check ("h", H, True)];
   begin
      for Item of Items loop
         if Item.Kind /= Ok then
            return Item;
         end if;
      end loop;
      return M.Check ("t_cmb", T_Cmb, True);
   end Check_All;

   --  Cold dark matter part of equations 19 and 20.
   function T0_Tilde (Q, Alpha, Beta : Real) return Real is
      L  : constant Real := Ln (E_Const + 1.8 * Beta * Q);
      Cc : constant Real :=
        14.2 / Alpha + 386.0 / (1.0 + 69.9 * Powf (Q, 1.08));
   begin
      return L / (L + Cc * Q * Q);
   end T0_Tilde;

   --  Equations 17 to 20.
   function Cdm (Q, Ks, Wm, Fb : Real) return Real is
      Fc      : constant Real := 1.0 - Fb;
      A1      : constant Real :=
        Powf (46.9 * Wm, 0.670) * (1.0 + Powf (32.1 * Wm, -0.532));
      A2      : constant Real :=
        Powf (12.0 * Wm, 0.424) * (1.0 + Powf (45.0 * Wm, -0.582));
      Alpha_C : constant Real := Powf (A1, -Fb) * Powf (A2, -(Fb * Fb * Fb));
      Cb1     : constant Real := 0.944 / (1.0 + Powf (458.0 * Wm, -0.708));
      Cb2     : constant Real := Powf (0.395 * Wm, -0.0266);
      Beta_C  : constant Real := 1.0 / (1.0 + Cb1 * (Powf (Fc, Cb2) - 1.0));
      F       : constant Real := 1.0 / (1.0 + Powf (Ks / 5.4, 4.0));
   begin
      return
        F
        * T0_Tilde (Q, 1.0, Beta_C)
        + (1.0 - F) * T0_Tilde (Q, Alpha_C, Beta_C);
   end Cdm;

   function Transfer_Eh98 (K, Omega_M, Omega_B, H, T_Cmb : Real) return Result
   is
      E       : constant Error :=
        Check_All (K, Omega_M, Omega_B, H, T_Cmb, False);
      Theta   : Real;
      Th2     : Real;
      Th4     : Real;
      Wm, Wb  : Real;
      Fb, Fc  : Real;
      Kk      : Real;
      Z_Eq    : Real;
      K_Eq    : Real;
      B1, B2  : Real;
      Z_D     : Real;
      R_D     : Real;
      R_Eq    : Real;
      S       : Real;
      K_Silk  : Real;
      Q, Ks   : Real;
      Tc      : Real;
      Y, Sy   : Real;
      G       : Real;
      Alpha_B : Real;
      Beta_N  : Real;
      S_Tilde : Real;
      Beta_B  : Real;
      X, J0   : Real;
      Silk    : Real;
      Tb      : Real;
   begin
      if E.Kind /= Ok then
         return (False, E);
      end if;
      Theta := T_Cmb / 2.7;
      Th2 := Theta * Theta;
      Th4 := Th2 * Th2;
      Wm := Omega_M * H * H;
      Wb := Omega_B * H * H;
      Fb := Omega_B / Omega_M;
      Fc := 1.0 - Fb;
      Kk := K * H;
      Z_Eq := 2.50e4 * Wm / Th4;
      K_Eq := 7.46e-2 * Wm / Th2;
      B1 := 0.313 * Powf (Wm, -0.419) * (1.0 + 0.607 * Powf (Wm, 0.674));
      B2 := 0.238 * Powf (Wm, 0.223);
      Z_D :=
        1291.0
        * Powf (Wm, 0.251)
        / (1.0 + 0.659 * Powf (Wm, 0.828))
        * (1.0 + B1 * Powf (Wb, B2));
      R_D := 31.5 * Wb / Th4 * 1000.0 / Z_D;
      R_Eq := 31.5 * Wb / Th4 * 1000.0 / Z_Eq;
      S :=
        2.0
        / (3.0 * K_Eq)
        * Sqrt (6.0 / R_Eq)
        * Ln ((Sqrt (1.0 + R_D) + Sqrt (R_D + R_Eq)) / (1.0 + Sqrt (R_Eq)));
      K_Silk :=
        1.6
        * Powf (Wb, 0.52)
        * Powf (Wm, 0.73)
        * (1.0 + Powf (10.4 * Wm, -0.95));
      Q := Kk / (13.41 * K_Eq);
      Ks := Kk * S;
      Tc := Cdm (Q, Ks, Wm, Fb);
      Y := (1.0 + Z_Eq) / (1.0 + Z_D);
      Sy := Sqrt (1.0 + Y);
      G := Y * (-6.0 * Sy + (2.0 + 3.0 * Y) * Ln ((Sy + 1.0) / (Sy - 1.0)));
      Alpha_B := 2.07 * K_Eq * S * Powf (1.0 + R_D, -0.75) * G;
      Beta_N := 8.41 * Powf (Wm, 0.435);
      S_Tilde := S / Cbrt (1.0 + Powf (Beta_N / Ks, 3.0));
      Beta_B :=
        0.5 + Fb + (3.0 - 2.0 * Fb) * Sqrt (Powf (17.2 * Wm, 2.0) + 1.0);
      X := Kk * S_Tilde;
      J0 := (if X < 1.0e-8 then 1.0 else Sin (X) / X);
      Silk := Exp (-Powf (Kk / K_Silk, 1.4));
      Tb :=
        (T0_Tilde (Q, 1.0, 1.0)
         / (1.0 + Powf (Ks / 5.2, 2.0))
         + Alpha_B / (1.0 + Powf (Beta_B / Ks, 3.0)) * Silk)
        * J0;
      return M.Value (Fb * Tb + Fc * Tc);
   end Transfer_Eh98;

   function Transfer_Eh98_Nowiggle
     (K, Omega_M, Omega_B, H, T_Cmb : Real) return Result
   is
      E       : constant Error :=
        Check_All (K, Omega_M, Omega_B, H, T_Cmb, True);
      Theta   : Real;
      Wm, Wb  : Real;
      Fb      : Real;
      S       : Real;
      Alpha_G : Real;
      Ks      : Real;
      Gamma   : Real;
      Q       : Real;
      L0, C0  : Real;
   begin
      if E.Kind /= Ok then
         return (False, E);
      end if;
      Theta := T_Cmb / 2.7;
      Wm := Omega_M * H * H;
      Wb := Omega_B * H * H;
      Fb := Omega_B / Omega_M;
      S := 44.5 * Ln (9.83 / Wm) / Sqrt (1.0 + 10.0 * Powf (Wb, 0.75));
      Alpha_G :=
        1.0 - 0.328 * Ln (431.0 * Wm) * Fb + 0.38 * Ln (22.3 * Wm) * Fb * Fb;
      Ks := K * H * S;
      Gamma :=
        Omega_M
        * H
        * (Alpha_G + (1.0 - Alpha_G) / (1.0 + Powf (0.43 * Ks, 4.0)));
      Q := K * Theta * Theta / Gamma;
      L0 := Ln (2.0 * E_Const + 1.8 * Q);
      C0 := 14.2 + 731.0 / (1.0 + 62.5 * Q);
      return M.Value (L0 / (L0 + C0 * Q * Q));
   end Transfer_Eh98_Nowiggle;
end Ricemath_Cosmo.Transfer;
