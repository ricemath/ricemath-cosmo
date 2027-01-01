--  Written by a generator from the key table of src/settings.rs.
--  Do not edit by hand.

package Ricemath_Cosmo.Settings_Info
  with SPARK_Mode => Off
is
   Big : constant Long_Float := Long_Float'Last;

   type Text_Access is access constant String;

   type Key_Text is record
      Key, Unit, Citation, Locator, Text : Text_Access;
      Min                                : Long_Float;
      Min_Open                           : Boolean;
      Max                                : Long_Float;
   end record;

   Key_Count : constant := 34;
   type Key_Array is array (1 .. Key_Count) of Key_Text;

   --  The table, in the order of the Rust KEYS.
   function Table (Index : Positive) return Key_Text
   with Pre => Index <= Key_Count;
private
   L1   : aliased constant String := "parameters";
   L2   : aliased constant String := "name";
   L3   : aliased constant String :=
     "Planck Collaboration 2020 (2018 results VI), A&A 6"
     & "41, A6, arXiv:1807.06209";
   L4   : aliased constant String := "Table 2, column TT,TE,EE+lowE+lensing";
   L5   : aliased constant String := "named set of cosmological parameters";
   L6   : aliased constant String := "parameters.h0";
   L7   : aliased constant String := "km/s/Mpc";
   L8   : aliased constant String :=
     "Planck Collaboration 2020 (2018 results VI), A&A 6"
     & "41, A6, arXiv:1807.06209";
   L9   : aliased constant String := "Table 2, column TT,TE,EE+lowE+lensing";
   L10  : aliased constant String := "Hubble constant";
   L11  : aliased constant String := "parameters.om0";
   L12  : aliased constant String := "1";
   L13  : aliased constant String :=
     "Planck Collaboration 2020 (2018 results VI), A&A 6"
     & "41, A6, arXiv:1807.06209";
   L14  : aliased constant String := "Table 2, column TT,TE,EE+lowE+lensing";
   L15  : aliased constant String := "matter density, fraction of critical";
   L16  : aliased constant String := "parameters.ob_h2";
   L17  : aliased constant String := "1";
   L18  : aliased constant String :=
     "Planck Collaboration 2020 (2018 results VI), A&A 6"
     & "41, A6, arXiv:1807.06209";
   L19  : aliased constant String := "Table 2, column TT,TE,EE+lowE+lensing";
   L20  : aliased constant String := "baryon density Omega_b h^2";
   L21  : aliased constant String := "parameters.n_s";
   L22  : aliased constant String := "1";
   L23  : aliased constant String :=
     "Planck Collaboration 2020 (2018 results VI), A&A 6"
     & "41, A6, arXiv:1807.06209";
   L24  : aliased constant String := "Table 2, column TT,TE,EE+lowE+lensing";
   L25  : aliased constant String := "scalar spectral index";
   L26  : aliased constant String := "parameters.sigma8";
   L27  : aliased constant String := "1";
   L28  : aliased constant String :=
     "Planck Collaboration 2020 (2018 results VI), A&A 6"
     & "41, A6, arXiv:1807.06209";
   L29  : aliased constant String := "Table 2, column TT,TE,EE+lowE+lensing";
   L30  : aliased constant String := "matter fluctuation amplitude sigma_8";
   L31  : aliased constant String := "parameters.t_cmb0";
   L32  : aliased constant String := "K";
   L33  : aliased constant String :=
     "Planck Collaboration 2020 (2018 results VI), A&A 6"
     & "41, A6, arXiv:1807.06209";
   L34  : aliased constant String := "text of the paper";
   L35  : aliased constant String := "CMB temperature today";
   L36  : aliased constant String := "parameters.n_eff";
   L37  : aliased constant String := "1";
   L38  : aliased constant String :=
     "Planck Collaboration 2020 (2018 results VI), A&A 6"
     & "41, A6, arXiv:1807.06209";
   L39  : aliased constant String := "text of the paper";
   L40  : aliased constant String := "effective number of neutrino species";
   L41  : aliased constant String := "include_radiation";
   L42  : aliased constant String := "1";
   L43  : aliased constant String := "choice of the library";
   L44  : aliased constant String := "missing";
   L45  : aliased constant String :=
     "1 with photons and massless neutrinos, 0 without";
   L46  : aliased constant String := "w0";
   L47  : aliased constant String := "1";
   L48  : aliased constant String := "choice of the library";
   L49  : aliased constant String := "missing";
   L50  : aliased constant String := "dark energy equation of state today";
   L51  : aliased constant String := "wa";
   L52  : aliased constant String := "1";
   L53  : aliased constant String := "choice of the library";
   L54  : aliased constant String := "missing";
   L55  : aliased constant String :=
     "change of the equation of state with 1 - a";
   L56  : aliased constant String := "halo_overdensity";
   L57  : aliased constant String := "1";
   L58  : aliased constant String := "choice of the library";
   L59  : aliased constant String := "missing";
   L60  : aliased constant String :=
     "halo overdensity; not used with virial_bn98";
   L61  : aliased constant String := "halo_reference";
   L62  : aliased constant String := "name";
   L63  : aliased constant String := "choice of the library";
   L64  : aliased constant String := "missing";
   L65  : aliased constant String := "critical, mean or virial_bn98";
   L66  : aliased constant String := "concentration_relation";
   L67  : aliased constant String := "name";
   L68  : aliased constant String :=
     "Dutton & Maccio 2014, MNRAS 441, 3359, arXiv:1402."
     & "7073, Eqs. 8, 10, 11";
   L69  : aliased constant String := "Eqs. 8, 10, 11";
   L70  : aliased constant String := "named concentration-mass relation";
   L71  : aliased constant String := "concentration_relation.a";
   L72  : aliased constant String := "1";
   L73  : aliased constant String :=
     "Dutton & Maccio 2014, MNRAS 441, 3359, arXiv:1402."
     & "7073, Eqs. 8, 10, 11";
   L74  : aliased constant String := "missing";
   L75  : aliased constant String := "power law amplitude";
   L76  : aliased constant String := "concentration_relation.b";
   L77  : aliased constant String := "1";
   L78  : aliased constant String :=
     "Dutton & Maccio 2014, MNRAS 441, 3359, arXiv:1402."
     & "7073, Eqs. 8, 10, 11";
   L79  : aliased constant String := "missing";
   L80  : aliased constant String := "power law mass exponent";
   L81  : aliased constant String := "concentration_relation.d";
   L82  : aliased constant String := "1";
   L83  : aliased constant String :=
     "Dutton & Maccio 2014, MNRAS 441, 3359, arXiv:1402."
     & "7073, Eqs. 8, 10, 11";
   L84  : aliased constant String := "missing";
   L85  : aliased constant String := "power law redshift exponent";
   L86  : aliased constant String := "concentration_relation.a_0";
   L87  : aliased constant String := "1";
   L88  : aliased constant String :=
     "Dutton & Maccio 2014, MNRAS 441, 3359, arXiv:1402."
     & "7073, Eqs. 8, 10, 11";
   L89  : aliased constant String := "Eq. 10";
   L90  : aliased constant String := "log-linear a at z = 0";
   L91  : aliased constant String := "concentration_relation.a_inf";
   L92  : aliased constant String := "1";
   L93  : aliased constant String :=
     "Dutton & Maccio 2014, MNRAS 441, 3359, arXiv:1402."
     & "7073, Eqs. 8, 10, 11";
   L94  : aliased constant String := "Eq. 10";
   L95  : aliased constant String := "log-linear a at high z";
   L96  : aliased constant String := "concentration_relation.k";
   L97  : aliased constant String := "1";
   L98  : aliased constant String :=
     "Dutton & Maccio 2014, MNRAS 441, 3359, arXiv:1402."
     & "7073, Eqs. 8, 10, 11";
   L99  : aliased constant String := "Eq. 10";
   L100 : aliased constant String := "log-linear rate k";
   L101 : aliased constant String := "concentration_relation.p";
   L102 : aliased constant String := "1";
   L103 : aliased constant String :=
     "Dutton & Maccio 2014, MNRAS 441, 3359, arXiv:1402."
     & "7073, Eqs. 8, 10, 11";
   L104 : aliased constant String := "Eq. 10";
   L105 : aliased constant String := "log-linear exponent p";
   L106 : aliased constant String := "concentration_relation.b_0";
   L107 : aliased constant String := "1";
   L108 : aliased constant String :=
     "Dutton & Maccio 2014, MNRAS 441, 3359, arXiv:1402."
     & "7073, Eqs. 8, 10, 11";
   L109 : aliased constant String := "Eq. 11";
   L110 : aliased constant String := "log-linear b at z = 0";
   L111 : aliased constant String := "concentration_relation.b_1";
   L112 : aliased constant String := "1";
   L113 : aliased constant String :=
     "Dutton & Maccio 2014, MNRAS 441, 3359, arXiv:1402."
     & "7073, Eqs. 8, 10, 11";
   L114 : aliased constant String := "Eq. 11";
   L115 : aliased constant String := "log-linear change of b with z";
   L116 : aliased constant String :=
     "concentration_relation.pivot_mass_msun_per_h";
   L117 : aliased constant String := "M_sun/h";
   L118 : aliased constant String :=
     "Dutton & Maccio 2014, MNRAS 441, 3359, arXiv:1402."
     & "7073, Eqs. 8, 10, 11";
   L119 : aliased constant String := "missing";
   L120 : aliased constant String := "pivot mass";
   L121 : aliased constant String := "concentration_relation.scatter_log10_c";
   L122 : aliased constant String := "dex";
   L123 : aliased constant String :=
     "Dutton & Maccio 2014, MNRAS 441, 3359, arXiv:1402."
     & "7073, Eqs. 8, 10, 11";
   L124 : aliased constant String := "missing";
   L125 : aliased constant String :=
     "scatter in log10 c; not used by the functions";
   L126 : aliased constant String := "multiplicity_function";
   L127 : aliased constant String := "name";
   L128 : aliased constant String :=
     "Tinker et al. 2008, ApJ 688, 709, arXiv:0803.2706,"
     & " Table 2 and Eqs. 2, 3, 5-8";
   L129 : aliased constant String := "Table 2";
   L130 : aliased constant String := "named halo multiplicity function";
   L131 : aliased constant String := "multiplicity_function.a_amp";
   L132 : aliased constant String := "1";
   L133 : aliased constant String :=
     "Tinker et al. 2008, ApJ 688, 709, arXiv:0803.2706,"
     & " Table 2 and Eqs. 2, 3, 5-8";
   L134 : aliased constant String := "Table 2";
   L135 : aliased constant String := "amplitude A at z = 0";
   L136 : aliased constant String := "multiplicity_function.a_slope";
   L137 : aliased constant String := "1";
   L138 : aliased constant String :=
     "Tinker et al. 2008, ApJ 688, 709, arXiv:0803.2706,"
     & " Table 2 and Eqs. 2, 3, 5-8";
   L139 : aliased constant String := "Table 2";
   L140 : aliased constant String := "slope a at z = 0";
   L141 : aliased constant String := "multiplicity_function.b_scale";
   L142 : aliased constant String := "1";
   L143 : aliased constant String :=
     "Tinker et al. 2008, ApJ 688, 709, arXiv:0803.2706,"
     & " Table 2 and Eqs. 2, 3, 5-8";
   L144 : aliased constant String := "Table 2";
   L145 : aliased constant String := "scale b at z = 0";
   L146 : aliased constant String := "multiplicity_function.c_cut";
   L147 : aliased constant String := "1";
   L148 : aliased constant String :=
     "Tinker et al. 2008, ApJ 688, 709, arXiv:0803.2706,"
     & " Table 2 and Eqs. 2, 3, 5-8";
   L149 : aliased constant String := "Table 2";
   L150 : aliased constant String := "cut c at z = 0";
   L151 : aliased constant String := "multiplicity_function.z_exponents_0";
   L152 : aliased constant String := "1";
   L153 : aliased constant String :=
     "Tinker et al. 2008, ApJ 688, 709, arXiv:0803.2706,"
     & " Table 2 and Eqs. 2, 3, 5-8";
   L154 : aliased constant String := "missing";
   L155 : aliased constant String := "exponent of (1+z) of A";
   L156 : aliased constant String := "multiplicity_function.z_exponents_1";
   L157 : aliased constant String := "1";
   L158 : aliased constant String :=
     "Tinker et al. 2008, ApJ 688, 709, arXiv:0803.2706,"
     & " Table 2 and Eqs. 2, 3, 5-8";
   L159 : aliased constant String := "missing";
   L160 : aliased constant String := "exponent of (1+z) of a";
   L161 : aliased constant String := "multiplicity_function.z_exponents_2";
   L162 : aliased constant String := "1";
   L163 : aliased constant String :=
     "Tinker et al. 2008, ApJ 688, 709, arXiv:0803.2706,"
     & " Table 2 and Eqs. 2, 3, 5-8";
   L164 : aliased constant String := "missing";
   L165 : aliased constant String := "exponent of (1+z) of b";
   L166 : aliased constant String := "multiplicity_function.z_exponents_3";
   L167 : aliased constant String := "1";
   L168 : aliased constant String :=
     "Tinker et al. 2008, ApJ 688, 709, arXiv:0803.2706,"
     & " Table 2 and Eqs. 2, 3, 5-8";
   L169 : aliased constant String := "missing";
   L170 : aliased constant String := "exponent of (1+z) of c";
   Data : constant Key_Array :=
     [(L1'Access, L2'Access, L3'Access, L4'Access, L5'Access, -Big, True, Big),
      (L6'Access, L7'Access, L8'Access, L9'Access, L10'Access, 0.0, True, Big),
      (L11'Access,
       L12'Access,
       L13'Access,
       L14'Access,
       L15'Access,
       0.0,
       True,
       1.0),
      (L16'Access,
       L17'Access,
       L18'Access,
       L19'Access,
       L20'Access,
       0.0,
       True,
       Big),
      (L21'Access,
       L22'Access,
       L23'Access,
       L24'Access,
       L25'Access,
       -Big,
       True,
       Big),
      (L26'Access,
       L27'Access,
       L28'Access,
       L29'Access,
       L30'Access,
       0.0,
       True,
       Big),
      (L31'Access,
       L32'Access,
       L33'Access,
       L34'Access,
       L35'Access,
       0.0,
       False,
       Big),
      (L36'Access,
       L37'Access,
       L38'Access,
       L39'Access,
       L40'Access,
       0.0,
       False,
       Big),
      (L41'Access,
       L42'Access,
       L43'Access,
       L44'Access,
       L45'Access,
       0.0,
       False,
       1.0),
      (L46'Access,
       L47'Access,
       L48'Access,
       L49'Access,
       L50'Access,
       -Big,
       True,
       Big),
      (L51'Access,
       L52'Access,
       L53'Access,
       L54'Access,
       L55'Access,
       -Big,
       True,
       Big),
      (L56'Access,
       L57'Access,
       L58'Access,
       L59'Access,
       L60'Access,
       0.0,
       True,
       Big),
      (L61'Access,
       L62'Access,
       L63'Access,
       L64'Access,
       L65'Access,
       -Big,
       True,
       Big),
      (L66'Access,
       L67'Access,
       L68'Access,
       L69'Access,
       L70'Access,
       -Big,
       True,
       Big),
      (L71'Access,
       L72'Access,
       L73'Access,
       L74'Access,
       L75'Access,
       -Big,
       True,
       Big),
      (L76'Access,
       L77'Access,
       L78'Access,
       L79'Access,
       L80'Access,
       -Big,
       True,
       Big),
      (L81'Access,
       L82'Access,
       L83'Access,
       L84'Access,
       L85'Access,
       -Big,
       True,
       Big),
      (L86'Access,
       L87'Access,
       L88'Access,
       L89'Access,
       L90'Access,
       -Big,
       True,
       Big),
      (L91'Access,
       L92'Access,
       L93'Access,
       L94'Access,
       L95'Access,
       -Big,
       True,
       Big),
      (L96'Access,
       L97'Access,
       L98'Access,
       L99'Access,
       L100'Access,
       -Big,
       True,
       Big),
      (L101'Access,
       L102'Access,
       L103'Access,
       L104'Access,
       L105'Access,
       -Big,
       True,
       Big),
      (L106'Access,
       L107'Access,
       L108'Access,
       L109'Access,
       L110'Access,
       -Big,
       True,
       Big),
      (L111'Access,
       L112'Access,
       L113'Access,
       L114'Access,
       L115'Access,
       -Big,
       True,
       Big),
      (L116'Access,
       L117'Access,
       L118'Access,
       L119'Access,
       L120'Access,
       0.0,
       True,
       Big),
      (L121'Access,
       L122'Access,
       L123'Access,
       L124'Access,
       L125'Access,
       0.0,
       False,
       Big),
      (L126'Access,
       L127'Access,
       L128'Access,
       L129'Access,
       L130'Access,
       -Big,
       True,
       Big),
      (L131'Access,
       L132'Access,
       L133'Access,
       L134'Access,
       L135'Access,
       -Big,
       True,
       Big),
      (L136'Access,
       L137'Access,
       L138'Access,
       L139'Access,
       L140'Access,
       -Big,
       True,
       Big),
      (L141'Access,
       L142'Access,
       L143'Access,
       L144'Access,
       L145'Access,
       -Big,
       True,
       Big),
      (L146'Access,
       L147'Access,
       L148'Access,
       L149'Access,
       L150'Access,
       -Big,
       True,
       Big),
      (L151'Access,
       L152'Access,
       L153'Access,
       L154'Access,
       L155'Access,
       -Big,
       True,
       Big),
      (L156'Access,
       L157'Access,
       L158'Access,
       L159'Access,
       L160'Access,
       -Big,
       True,
       Big),
      (L161'Access,
       L162'Access,
       L163'Access,
       L164'Access,
       L165'Access,
       -Big,
       True,
       Big),
      (L166'Access,
       L167'Access,
       L168'Access,
       L169'Access,
       L170'Access,
       -Big,
       True,
       Big)];
   function Table (Index : Positive) return Key_Text
   is (Data (Index));
end Ricemath_Cosmo.Settings_Info;
