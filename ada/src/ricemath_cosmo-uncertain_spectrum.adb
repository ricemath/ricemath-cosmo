with Ricemath_Cosmo.Density;
with Ricemath_Cosmo.Power_Spectrum;
with Ricemath_Cosmo.Transfer;
with Ricemath_Cosmo.Transverse;

package body Ricemath_Cosmo.Uncertain_Spectrum
  with SPARK_Mode => Off --  Floating point derivative formulas.
is
   package Dn is new Ricemath_Cosmo.Density (M);
   package Tr is new Ricemath_Cosmo.Transverse (M);
   package Tf is new Ricemath_Cosmo.Transfer (M);
   package Ps is new Ricemath_Cosmo.Power_Spectrum (M);

   type Inputs is array (Input_Index) of Real;
   type Measures is array (Input_Index) of Measured;

   --  The central difference of the plain function in each input gives the
   --  gradient; one side is used when the other side is not defined.
   function Run
     (F    : not null access function (X : Inputs) return Result;
      N    : Positive;
      X    : Measures;
      Low  : Inputs;
      High : Inputs;
      R    : Correlation;
      Name : String) return Measured_Result
   is
      V    : Inputs := [others => 0.0];
      P    : Result;
      G, W : Gradient := [others => 0.0];
      O    : Output;
      Err  : Error;
   begin
      for I in 1 .. N loop
         V (I) := X (I).Value;
         Err := Check_Std_Dev (X (I).Std_Dev);
         if Err.Kind /= Ok then
            return (False, Err);
         end if;
      end loop;
      P := F (V);
      if not P.Ok then
         return (False, P.Err);
      end if;
      for I in 1 .. N loop
         W (I) := X (I).Std_Dev;
         declare
            H  : constant Real :=
              1.0E-5 * (if V (I) /= 0.0 then abs V (I) else 1.0);
            Hi : Inputs := V;
            Lo : Inputs := V;
         begin
            Hi (I) := V (I) + H;
            Lo (I) := V (I) - H;
            declare
               A : constant Result := F (Hi);
               B : constant Result := F (Lo);
            begin
               if A.Ok and then B.Ok then
                  G (I) := (A.Value - B.Value) / (2.0 * H);
               elsif A.Ok then
                  G (I) := (A.Value - P.Value) / H;
               elsif B.Ok then
                  G (I) := (P.Value - B.Value) / H;
               end if;
            end;
         end;
      end loop;
      O := Make (P.Value, G, W, R, X (1), Low (1), High (1), Name);
      for I in 2 .. N loop
         exit when O.Note /= No_Note;
         O := Make (P.Value, G, W, R, X (I), Low (I), High (I), Name);
      end loop;
      return (True, O);
   end Run;

   No_Low : constant Inputs := [others => 0.0];
   Top    : constant Inputs := [others => Real'Last];
   Any    : constant Real := -Real'Last;

   function Growth_Factor
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is
      function Ev (X : Inputs) return Result
      is (Dn.Growth_Factor (C, X (1)));
   begin
      return
        Run
          (Ev'Access,
           1,
           [1 => Z, others => <>],
           [others => -1.0],
           Top,
           R,
           "z");
   end Growth_Factor;

   function Growth_Rate
     (C : Cosmology; Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is
      function Ev (X : Inputs) return Result
      is (Dn.Growth_Rate (C, X (1)));
   begin
      return
        Run
          (Ev'Access,
           1,
           [1 => Z, others => <>],
           [others => -1.0],
           Top,
           R,
           "z");
   end Growth_Rate;

   function Sound_Horizon
     (C : Cosmology; Ob0, Z : Measured; R : Correlation := Identity)
      return Measured_Result
   is
      function Ev (X : Inputs) return Result
      is (Tr.Sound_Horizon (C, X (1), X (2)));
   begin
      return
        Run
          (Ev'Access,
           2,
           [1 => Ob0, 2 => Z, others => <>],
           [1 => 0.0, 2 => -1.0, others => 0.0],
           [1 => Om0 (C), others => Real'Last],
           R,
           "input");
   end Sound_Horizon;

   function Transfer_Eh98
     (K, Omega_M, Omega_B, H, T_Cmb : Measured; R : Correlation := Identity)
      return Measured_Result
   is
      function Ev (X : Inputs) return Result
      is (Tf.Transfer_Eh98 (X (1), X (2), X (3), X (4), X (5)));
   begin
      return
        Run
          (Ev'Access,
           5,
           [1      => K,
            2      => Omega_M,
            3      => Omega_B,
            4      => H,
            5      => T_Cmb,
            others => <>],
           No_Low,
           [3 => Omega_M.Value, others => Real'Last],
           R,
           "input");
   end Transfer_Eh98;

   function Transfer_Eh98_Nowiggle
     (K, Omega_M, Omega_B, H, T_Cmb : Measured; R : Correlation := Identity)
      return Measured_Result
   is
      function Ev (X : Inputs) return Result
      is (Tf.Transfer_Eh98_Nowiggle (X (1), X (2), X (3), X (4), X (5)));
   begin
      return
        Run
          (Ev'Access,
           5,
           [1      => K,
            2      => Omega_M,
            3      => Omega_B,
            4      => H,
            5      => T_Cmb,
            others => <>],
           No_Low,
           [3 => Omega_M.Value, others => Real'Last],
           R,
           "input");
   end Transfer_Eh98_Nowiggle;

   function Power_Spectrum_Eh98
     (C                                    : Cosmology;
      K, Z, N_S, Amplitude, Omega_B, T_Cmb : Measured;
      R                                    : Correlation := Identity)
      return Measured_Result
   is
      function Ev (X : Inputs) return Result
      is (Ps.Power_Spectrum_Eh98
            (C, X (1), X (2), X (3), X (4), X (5), X (6)));
   begin
      return
        Run
          (Ev'Access,
           6,
           [1      => K,
            2      => Z,
            3      => N_S,
            4      => Amplitude,
            5      => Omega_B,
            6      => T_Cmb,
            others => <>],
           [1 => 0.0, 2 => -1.0, 3 => Any, others => 0.0],
           [5 => Om0 (C), others => Real'Last],
           R,
           "input");
   end Power_Spectrum_Eh98;

   function Sigma8_From_Amplitude
     (C                              : Cosmology;
      N_S, Amplitude, Omega_B, T_Cmb : Measured;
      R                              : Correlation := Identity)
      return Measured_Result
   is
      function Ev (X : Inputs) return Result
      is (Ps.Sigma8_From_Amplitude (C, X (1), X (2), X (3), X (4)));
   begin
      return
        Run
          (Ev'Access,
           4,
           [1 => N_S, 2 => Amplitude, 3 => Omega_B, 4 => T_Cmb, others => <>],
           [1 => Any, others => 0.0],
           [3 => Om0 (C), others => Real'Last],
           R,
           "input");
   end Sigma8_From_Amplitude;

   function Amplitude_From_Sigma8
     (C                           : Cosmology;
      N_S, Sigma8, Omega_B, T_Cmb : Measured;
      R                           : Correlation := Identity)
      return Measured_Result
   is
      function Ev (X : Inputs) return Result
      is (Ps.Amplitude_From_Sigma8 (C, X (1), X (2), X (3), X (4)));
   begin
      return
        Run
          (Ev'Access,
           4,
           [1 => N_S, 2 => Sigma8, 3 => Omega_B, 4 => T_Cmb, others => <>],
           [1 => Any, others => 0.0],
           [3 => Om0 (C), others => Real'Last],
           R,
           "input");
   end Amplitude_From_Sigma8;
end Ricemath_Cosmo.Uncertain_Spectrum;
