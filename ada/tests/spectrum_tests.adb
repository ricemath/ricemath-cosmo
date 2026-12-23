with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;   use Fixture_Reader;
with Ricemath_Cosmo;   use Ricemath_Cosmo;
with Ricemath_Cosmo.Model;
with Ricemath_Cosmo.Power_Spectrum;
with Ricemath_Cosmo.Recombination;
with Ricemath_Cosmo.Transfer;

--  Given the reference files of tests/data, each function of the spectrum
--  chain is replayed at the bound of the Rust tests, and invalid input gives
--  Invalid_Input with the name of the Rust function.
procedure Spectrum_Tests is
   package M is new Ricemath_Cosmo.Model (Long_Float);
   package Pw is new Ricemath_Cosmo.Power_Spectrum (M);
   package Tr is new Ricemath_Cosmo.Transfer (M);
   package Rc is new Ricemath_Cosmo.Recombination (M);
   package Mf is new Ricemath_Cosmo.Model (Float);
   package Rf is new Ricemath_Cosmo.Recombination (Mf);
   function Num (Tab : Table; I : Positive; F : String) return Long_Float is
      X : Long_Float;
      P : Boolean;
   begin
      Number (Field (Tab, I, F), X, P);
      return X;
   end Num;
   function Is_Name (E : Error; N : Character) return Boolean
   is (E.Kind = Invalid_Input and then E.Name_Text (1) = N);

   --  Given recombination.tsv, both fits agree at k * eps * |o|.
   procedure Recombination is
      Tab  : constant Table := Read ("../tests/data/recombination.tsv");
      Rows : Natural := 0;
      Y    : Long_Float;
      Ok   : Boolean;
   begin
      for I in 1 .. Natural (Tab.Rows.Length) loop
         declare
            Wb  : constant Long_Float := Num (Tab, I, "baryon_h2");
            Wm  : constant Long_Float := Num (Tab, I, "matter_h2");
            O   : constant Long_Float := Num (Tab, I, "o");
            Hs  : constant Boolean :=
              Field (Tab, I, "function") = "recombination_redshift_hs96";
            Eps : constant Long_Float :=
              (if Field (Tab, I, "type") = "f64"
               then Long_Float'Model_Epsilon
               else Long_Float (Float'Model_Epsilon));
         begin
            if Field (Tab, I, "type") = "f64" then
               declare
                  R : constant M.Types.Result :=
                    (if Hs
                     then Rc.Recombination_Redshift_Hs96 (Wb, Wm)
                     else Rc.Drag_Redshift_Eh98 (Wb, Wm));
               begin
                  Ok := R.Ok;
                  Y := (if R.Ok then R.Value else 0.0);
               end;
            else
               declare
                  R : constant Mf.Types.Result :=
                    (if Hs
                     then Rf.Recombination_Redshift_Hs96
                         (Float (Wb), Float (Wm))
                     else Rf.Drag_Redshift_Eh98 (Float (Wb), Float (Wm)));
               begin
                  Ok := R.Ok;
                  Y := (if R.Ok then Long_Float (R.Value) else 0.0);
               end;
            end if;
            Assert
              (Ok
               and then abs (Y - O) <= Num (Tab, I, "k") * Eps * abs O,
               "recombination row" & Integer'Image (I));
            Rows := Rows + 1;
         end;
      end loop;
      Assert (Rows = 180, "recombination rows");
      Assert
        (Is_Name (Rc.Recombination_Redshift_Hs96 (0.001, 0.143).Err, 'b'),
         "baryon_h2");
      Assert
        (Is_Name (Rc.Drag_Redshift_Eh98 (0.0224, 0.5).Err, 'm'),
         "matter_h2");
   end Recombination;

   --  Given transfer_eh98.tsv, both transfer functions agree at rel*(|o|+1e-3).
   procedure Transfer is
      Tab : constant Table := Read ("../tests/data/transfer_eh98.tsv");
   begin
      for I in 1 .. Natural (Tab.Rows.Length) loop
         declare
            Wiggle : constant Boolean :=
              Field (Tab, I, "function") = "transfer_eh98";
            Args   : constant array (1 .. 5) of Long_Float :=
              [Num (Tab, I, "k"),
               Num (Tab, I, "omega_m"),
               Num (Tab, I, "omega_b"),
               Num (Tab, I, "h"),
               Num (Tab, I, "t_cmb")];
            R      : constant M.Types.Result :=
              (if Wiggle
               then Tr.Transfer_Eh98 (Args (1), Args (2), Args (3), Args (4),
                                      Args (5))
               else Tr.Transfer_Eh98_Nowiggle
                   (Args (1), Args (2), Args (3), Args (4), Args (5)));
            O      : constant Long_Float := Num (Tab, I, "o");
         begin
            Assert
              (R.Ok
               and then abs (R.Value - O)
                        <= Num (Tab, I, "rel") * (abs O + 1.0e-3),
               "transfer row" & Integer'Image (I));
         end;
      end loop;
      Assert
        (Is_Name (Tr.Transfer_Eh98 (-1.0, 0.3, 0.05, 0.7, 2.725).Err, 'k'),
         "k");
      Assert
        (Is_Name
           (Tr.Transfer_Eh98_Nowiggle (1.0, 0.3, 0.4, 0.7, 2.725).Err, 'o')
         and then Tr.Transfer_Eh98_Nowiggle (1.0, 0.3, 0.0, 0.7, 2.725).Ok,
         "omega_b");
      Assert (Tr.Transfer_Eh98 (1.0, 0.3, 0.0, 0.7, 2.725).Err.Kind
              = Invalid_Input, "omega_b zero with wiggles");
   end Transfer;

   --  Given power_spectrum.tsv, power, sigma8 and amplitude agree at rel*|o|.
   procedure Spectrum is
      Tab : constant Table := Read ("../tests/data/power_spectrum.tsv");
   begin
      for I in 1 .. Natural (Tab.Rows.Length) loop
         declare
            C    : constant M.Model_Result :=
              M.Create
                (Num (Tab, I, "h") * 100.0,
                 Num (Tab, I, "omega_m"),
                 0.0,
                 (Kind => Lambda),
                 M.Types.Radiation_None,
                 True);
            Ns   : constant Long_Float := Num (Tab, I, "ns");
            A1   : constant Long_Float := Num (Tab, I, "arg1");
            Ob   : constant Long_Float := Num (Tab, I, "omega_b");
            Tc   : constant Long_Float := Num (Tab, I, "t_cmb");
            Name : constant String := Field (Tab, I, "function");
            R    : M.Types.Result;
            O    : constant Long_Float := Num (Tab, I, "o");
         begin
            Assert (C.Ok, "model");
            if Name = "power" then
               R := Pw.Power_Spectrum_Eh98
                      (C.Value, A1, Num (Tab, I, "arg2"), Ns, 2.5e4, Ob, Tc);
            elsif Name = "sigma8" then
               R := Pw.Sigma8_From_Amplitude (C.Value, Ns, A1, Ob, Tc);
            else
               R := Pw.Amplitude_From_Sigma8 (C.Value, Ns, A1, Ob, Tc);
            end if;
            Assert
              (R.Ok and then abs (R.Value - O) <= Num (Tab, I, "rel") * abs O,
               "spectrum row" & Integer'Image (I));
         end;
      end loop;
   end Spectrum;

   --  Given a flat model, invalid inputs name the first bad argument.
   procedure Invalid is
      C : constant M.Cosmology :=
        M.Create (70.0, 0.3, 0.0, (Kind => Lambda), M.Types.Radiation_None,
                  True).Value;
   begin
      Assert
        (Is_Name (Pw.Power_Spectrum_Eh98 (C, 0.1, -1.0, 0.96, 1.0, 0.05,
                                          2.725).Err, 'z'), "z");
      Assert
        (Is_Name (Pw.Sigma8_From_Amplitude (C, 0.96, -1.0, 0.05,
                                            2.725).Err, 'a'), "amplitude");
      Assert
        (Is_Name (Pw.Amplitude_From_Sigma8 (C, 0.96, 0.0, 0.05,
                                            2.725).Err, 's'), "sigma8");
      Assert
        (Pw.Power_Spectrum_Eh98 (C, 0.0, 0.0, -1.0, 1.0, 0.05, 2.725).Err.Kind
         = No_Value, "k = 0 with n_s below 0");
   end Invalid;
begin
   Recombination;
   Transfer;
   Spectrum;
   Invalid;
end Spectrum_Tests;
