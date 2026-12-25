--  Root of the Ada port of the Rust crate ricemath-cosmo.
--  SPARK_Mode On: this unit has no float arithmetic.

package Ricemath_Cosmo
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.1.2";

   --  Status kinds: one for each variant of the Rust Error, plus Ok.
   type Status_Kind is (Ok, Invalid_Input, No_Value, No_Convergence);

   Max_Text : constant := 80;
   subtype Text_Length is Natural range 0 .. Max_Text;

   --  An error is a value, not an exception.
   type Error (Kind : Status_Kind := Ok) is record
      case Kind is
         when Ok =>
            null;

         when Invalid_Input =>
            Name_Last   : Text_Length := 0;
            Name_Text   : String (1 .. Max_Text) := [others => ' '];
            Reason_Last : Text_Length := 0;
            Reason_Text : String (1 .. Max_Text) := [others => ' '];

         when No_Value | No_Convergence =>
            Why_Last : Text_Length := 0;
            Why_Text : String (1 .. Max_Text) := [others => ' '];
      end case;
   end record;

   function Invalid_Input_Error (Name, Reason : String) return Error
   with Pre => Name'Length <= Max_Text and then Reason'Length <= Max_Text;
   function No_Value_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text;
   function No_Convergence_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text;

   --  The text of the Rust Display of the error.
   function Message (E : Error) return String
   with Pre => E.Kind /= Ok;

   --  Enums of src/model.rs (the value parts are in the generic unit).
   type Dark_Energy_Kind is (Lambda, Constant_W, W0_Wa);

   --  Public constants of src/constants.rs as Long_Float values (C64 form).
   package Constants_64
     with SPARK_Mode => Off
   is

      Speed_Of_Light_M_S                  : constant Long_Float :=
        299_792_458.0;
      Speed_Of_Light_Km_S                 : constant Long_Float := 299_792.458;
      Gravitational_Constant              : constant Long_Float :=
        6.674_30e-11;
      Astronomical_Unit_M                 : constant Long_Float :=
        149_597_870_700.0;
      Parsec_M                            : constant Long_Float :=
        3.085_677_581_491_367e16;
      Megaparsec_M                        : constant Long_Float :=
        3.085_677_581_491_367e22;
      Julian_Year_S                       : constant Long_Float :=
        31_557_600.0;
      Gigayear_S                          : constant Long_Float := 3.155_76e16;
      Boltzmann_Constant                  : constant Long_Float :=
        1.380_649e-23;
      Planck_Constant                     : constant Long_Float :=
        6.626_070_15e-34;
      Stefan_Boltzmann_Constant           : constant Long_Float :=
        5.670_374_419_184_429_4e-8;
      Hubble_Time_Gyr_Km_S_Mpc            : constant Long_Float :=
        977.792_221_680_789_2;
      Critical_Density_Kg_M3_Per_H2       : constant Long_Float :=
        1.878_341_616_933_167_7e-30;
      Photon_Density_H2_Per_K4            : constant Long_Float :=
        0.004_481_620_089_297_255;
      Neutrino_Density_Per_Photon_Density : constant Long_Float :=
        0.227_107_317_660_238_95;
      Arcminute_Rad                       : constant Long_Float :=
        2.908_882_086_657_216e-4;
      Solar_Mass_Parameter_M3_S2          : constant Long_Float :=
        1.327_124_4e20;

      type Entry_Type is record
         Name  : String (1 .. 40);
         Value : Long_Float;
      end record;

      Table : constant array (1 .. 17) of Entry_Type :=
        [(Name  => "SPEED_OF_LIGHT_M_S                      ",
          Value => Speed_Of_Light_M_S),
         (Name  => "SPEED_OF_LIGHT_KM_S                     ",
          Value => Speed_Of_Light_Km_S),
         (Name  => "GRAVITATIONAL_CONSTANT                  ",
          Value => Gravitational_Constant),
         (Name  => "ASTRONOMICAL_UNIT_M                     ",
          Value => Astronomical_Unit_M),
         (Name  => "PARSEC_M                                ",
          Value => Parsec_M),
         (Name  => "MEGAPARSEC_M                            ",
          Value => Megaparsec_M),
         (Name  => "JULIAN_YEAR_S                           ",
          Value => Julian_Year_S),
         (Name  => "GIGAYEAR_S                              ",
          Value => Gigayear_S),
         (Name  => "BOLTZMANN_CONSTANT                      ",
          Value => Boltzmann_Constant),
         (Name  => "PLANCK_CONSTANT                         ",
          Value => Planck_Constant),
         (Name  => "STEFAN_BOLTZMANN_CONSTANT               ",
          Value => Stefan_Boltzmann_Constant),
         (Name  => "HUBBLE_TIME_GYR_KM_S_MPC                ",
          Value => Hubble_Time_Gyr_Km_S_Mpc),
         (Name  => "CRITICAL_DENSITY_KG_M3_PER_H2           ",
          Value => Critical_Density_Kg_M3_Per_H2),
         (Name  => "PHOTON_DENSITY_H2_PER_K4                ",
          Value => Photon_Density_H2_Per_K4),
         (Name  => "NEUTRINO_DENSITY_PER_PHOTON_DENSITY     ",
          Value => Neutrino_Density_Per_Photon_Density),
         (Name  => "ARCMINUTE_RAD                           ",
          Value => Arcminute_Rad),
         (Name  => "SOLAR_MASS_PARAMETER_M3_S2              ",
          Value => Solar_Mass_Parameter_M3_S2)];

   end Constants_64;

   --  A generic unit over the float type. SPARK_Mode Off: float arithmetic.
   generic
      type Real is digits <>;
   package Generic_Types with SPARK_Mode => Off is

      --  A constant that Rust builds from an f64 is built as Real (C64).
      function C (Value : Long_Float) return Real
      is (Real (Value));

      Speed_Of_Light_M_S : constant Real :=
        Real (Constants_64.Speed_Of_Light_M_S);
      Megaparsec_M       : constant Real := Real (Constants_64.Megaparsec_M);

      type Radiation is record
         T_Cmb0 : Real := 0.0;
         N_Eff  : Real := 0.0;
      end record;

      Radiation_None : constant Radiation := (T_Cmb0 => 0.0, N_Eff => 0.0);

      type Dark_Energy (Kind : Dark_Energy_Kind := Lambda) is record
         case Kind is
            when Lambda =>
               null;

            when Constant_W =>
               W : Real := -1.0;

            when W0_Wa =>
               W0, Wa : Real := 0.0;
         end case;
      end record;

      type Result (Ok : Boolean := False) is record
         case Ok is
            when True =>
               Value : Real := 0.0;

            when False =>
               Err : Error;
         end case;
      end record;

      function Table_Value (Index : Positive) return Real
      is (Real (Constants_64.Table (Index).Value));

   end Generic_Types;

   --  Instances for Float and Long_Float.
   package Instances
     with SPARK_Mode => Off
   is
      package Float_Types is new Generic_Types (Float);
      package Long_Float_Types is new Generic_Types (Long_Float);
   end Instances;

end Ricemath_Cosmo;
