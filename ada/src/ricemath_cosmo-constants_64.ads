--  Public constants of src/constants.rs as Long_Float values (C64 form).

package Ricemath_Cosmo.Constants_64
  with Pure
is

   Speed_Of_Light_M_S                  : constant Long_Float := 299_792_458.0;
   Speed_Of_Light_Km_S                 : constant Long_Float := 299_792.458;
   Gravitational_Constant              : constant Long_Float := 6.674_30e-11;
   Astronomical_Unit_M                 : constant Long_Float :=
     149_597_870_700.0;
   Parsec_M                            : constant Long_Float :=
     3.085_677_581_491_367e16;
   Megaparsec_M                        : constant Long_Float :=
     3.085_677_581_491_367e22;
   Julian_Year_S                       : constant Long_Float := 31_557_600.0;
   Gigayear_S                          : constant Long_Float := 3.155_76e16;
   Boltzmann_Constant                  : constant Long_Float := 1.380_649e-23;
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

   type Entry_Type is record
      Name  : String (1 .. 40);
      Value : Long_Float;
   end record;

   Table : constant array (1 .. 16) of Entry_Type :=
     [(Name  => "SPEED_OF_LIGHT_M_S                      ",
       Value => Speed_Of_Light_M_S),
      (Name  => "SPEED_OF_LIGHT_KM_S                     ",
       Value => Speed_Of_Light_Km_S),
      (Name  => "GRAVITATIONAL_CONSTANT                  ",
       Value => Gravitational_Constant),
      (Name  => "ASTRONOMICAL_UNIT_M                     ",
       Value => Astronomical_Unit_M),
      (Name => "PARSEC_M                                ", Value => Parsec_M),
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
       Value => Arcminute_Rad)];

end Ricemath_Cosmo.Constants_64;
