with Ada.Numerics;
with Ricemath_Cosmo.Density;
with Ricemath_Cosmo.Transfer;

package body Ricemath_Cosmo.Power_Spectrum
  with SPARK_Mode => Off --  Floating point integrals.
is
   use M.Ops;
   package Dens is new Ricemath_Cosmo.Density (M);
   package Tr is new Ricemath_Cosmo.Transfer (M);
   --  The variance integral is evaluated in Long_Float for both float
   --  types, as in the Rust crate.
   package L is new Ricemath_Cosmo.Model (Long_Float);
   package Lt is new Ricemath_Cosmo.Transfer (L);

   K_Min  : constant Long_Float := 1.0e-5;
   K_Max  : constant Long_Float := 30.0;
   Radius : constant Long_Float := 8.0;
   Pieces : constant := 512;
   Pi     : constant Long_Float := Ada.Numerics.Pi;

   function Power_Spectrum_Eh98
     (C : Cosmology; K, Z, N_S, Amplitude, Omega_B, T_Cmb : Real) return Result
   is
      Ez   : constant Error := Check ("z", Z);
      Ea   : constant Error := Check ("amplitude", Amplitude);
      T, D : Result;
      Kn   : Real;
   begin
      if Ez.Kind /= Ok then
         return (False, Ez);
      elsif not Is_Finite (N_S) then
         return (False, Invalid_Input_Error ("n_s", "must be finite"));
      elsif Ea.Kind /= Ok then
         return (False, Ea);
      end if;
      T := Tr.Transfer_Eh98 (K, Om0 (C), Omega_B, H0 (C) / 100.0, T_Cmb);
      if not T.Ok then
         return T;
      end if;
      D := Dens.Growth_Factor (C, Z);
      if not D.Ok then
         return D;
      end if;
      if K > 0.0 then
         Kn := Powf (K, N_S);
      elsif N_S > 0.0 then
         Kn := 0.0;
      else
         return (False, No_Value_Error ("k = 0 needs n_s > 0"));
      end if;
      return
        Value (Amplitude * Kn * (T.Value * T.Value) * (D.Value * D.Value));
   end Power_Spectrum_Eh98;

   function Unit_Variance
     (C : Cosmology; N_S, Omega_B, T_Cmb : Real) return L.Types.Result
   is
      use L.Ops;
      Probe : constant M.Types.Result :=
        Tr.Transfer_Eh98 (1.0, Om0 (C), Omega_B, H0 (C) / 100.0, T_Cmb);
      Om    : constant Long_Float := To_F64 (Om0 (C));
      Hh    : constant Long_Float := To_F64 (H0 (C)) / 100.0;
      Ob    : constant Long_Float := To_F64 (Omega_B);
      Tc    : constant Long_Float := To_F64 (T_Cmb);
      Ns    : constant Long_Float := To_F64 (N_S);
      Lo    : constant Long_Float := Ln (K_Min);
      Hi    : constant Long_Float := Ln (K_Max);
      Step  : constant Long_Float := (Hi - Lo) / Long_Float (Pieces);
      Sum   : Long_Float := 0.0;
      A, B  : Long_Float;
      Part  : L.Types.Result;

      function F (U : Long_Float) return Long_Float is
         Kk : constant Long_Float := Exp (U);
         X  : constant Long_Float := Kk * Radius;
         Y  : constant Long_Float := X * X;
         W  : Long_Float;
         T  : L.Types.Result;
      begin
         if X < 0.5 then
            W :=
              1.0
              - Y
                * (1.0
                   / 10.0
                   - Y
                     * (1.0
                        / 280.0
                        - Y
                          * (1.0
                             / 15120.0
                             - Y
                               * (1.0
                                  / 1330560.0
                                  - Y * (1.0 / 172972800.0)))));
         else
            W := 3.0 * (Sin (X) - X * Cos (X)) / (X * X * X);
         end if;
         T := Lt.Transfer_Eh98 (Kk, Om, Ob, Hh, Tc);
         if not T.Ok then
            return Sqrt (Long_Float'(-1.0));
         end if;
         return Powf (Kk, Ns + 3.0) * T.Value * T.Value * W * W;
      end F;
   begin
      if not Is_Finite (N_S) then
         return (False, Invalid_Input_Error ("n_s", "must be finite"));
      elsif not Probe.Ok then
         return (False, Probe.Err);
      end if;
      A := Lo;
      for I in 1 .. Pieces loop
         B := (if I = Pieces then Hi else Lo + Step * Long_Float (I));
         Part := L.Integrate (F'Access, A, B);
         if not Part.Ok then
            return Part;
         end if;
         Sum := Sum + Part.Value;
         A := B;
      end loop;
      return L.Value (Sum / (2.0 * Pi * Pi));
   end Unit_Variance;

   function Sigma8_From_Amplitude
     (C : Cosmology; N_S, Amplitude, Omega_B, T_Cmb : Real) return Result
   is
      E : constant Error := Check ("amplitude", Amplitude);
      V : L.Types.Result;
   begin
      if E.Kind /= Ok then
         return (False, E);
      end if;
      V := Unit_Variance (C, N_S, Omega_B, T_Cmb);
      if not V.Ok then
         return (False, V.Err);
      end if;
      return Value (Sqrt (Amplitude * From_F64 (V.Value)));
   end Sigma8_From_Amplitude;

   function Amplitude_From_Sigma8
     (C : Cosmology; N_S, Sigma8, Omega_B, T_Cmb : Real) return Result
   is
      E : constant Error := Check ("sigma8", Sigma8, True);
      V : L.Types.Result;
   begin
      if E.Kind /= Ok then
         return (False, E);
      end if;
      V := Unit_Variance (C, N_S, Omega_B, T_Cmb);
      if not V.Ok then
         return (False, V.Err);
      elsif V.Value <= 0.0 then
         return
           (False,
            No_Value_Error ("the variance for amplitude 1 is not positive"));
      end if;
      return Value ((Sigma8 * Sigma8) / From_F64 (V.Value));
   end Amplitude_From_Sigma8;
end Ricemath_Cosmo.Power_Spectrum;
