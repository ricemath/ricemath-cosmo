!> Flat and curved FLRW cosmology over the ricemath-cosmo C library.
!>
!> Each function has an optional status (0 is success) and an optional detail.
!> On an error the result is NaN and the program continues.
module ricemath_cosmo
    use, intrinsic :: iso_c_binding, only: c_char, c_double, c_float, c_int32_t, c_int64_t, &
            c_null_char, c_ptr, c_size_t, c_f_pointer
    use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
    implicit none
    private

    integer(c_int32_t), parameter, public :: COSMO_OK = 0
    integer(c_int32_t), parameter, public :: COSMO_INVALID_INPUT = 1
    integer(c_int32_t), parameter, public :: COSMO_NO_VALUE = 2
    integer(c_int32_t), parameter, public :: COSMO_NO_CONVERGENCE = 3
    integer(c_int32_t), parameter, public :: COSMO_NULL_POINTER = 4
    integer(c_int32_t), parameter, public :: COSMO_PANIC = 5
    integer(c_int32_t), parameter, public :: COSMO_UNKNOWN_ERROR = 6
    integer(c_int32_t), parameter, public :: COSMO_FLAT = 0
    integer(c_int32_t), parameter, public :: COSMO_CURVED = 1
    integer(c_int32_t), parameter, public :: COSMO_DE_LAMBDA = 0
    integer(c_int32_t), parameter, public :: COSMO_DE_CONSTANT_W = 1
    integer(c_int32_t), parameter, public :: COSMO_DE_W0WA = 2
    integer(c_int32_t), parameter, public :: COSMO_DETAIL_EXPECTED = 1
    integer(c_int32_t), parameter, public :: COSMO_DETAIL_FOUND = 2
    integer(c_int32_t), parameter, public :: COSMO_DETAIL_INDEX = 4
    integer(c_int32_t), parameter, public :: COSMO_DETAIL_EXPECTED_VALUE = 8
    integer(c_int32_t), parameter, public :: COSMO_DETAIL_FOUND_VALUE = 16

    !> Details of one error. Read the texts with cosmo_detail_field and cosmo_detail_reason.
    type, bind(c), public :: cosmo_error_detail
        integer(c_int32_t) :: code, set
        integer(c_int64_t) :: expected, found, index
        real(c_double) :: expected_value, found_value
        character(kind=c_char) :: field(32), reason(128)
    end type cosmo_error_detail

    !> Model parameters. h0 is in km/s/Mpc, t_cmb0 in K. Set h0 and om0.
    type, bind(c) :: cosmo_params
        real(c_double) :: h0 = 0
        real(c_double) :: om0 = 0
        real(c_double) :: ode0 = 0
        real(c_double) :: t_cmb0 = 0
        real(c_double) :: n_eff = 3.04_c_double
        real(c_double) :: w0 = -1
        real(c_double) :: wa = 0
        integer(c_int32_t) :: kind = COSMO_FLAT
        integer(c_int32_t) :: dark_energy = COSMO_DE_LAMBDA
    end type cosmo_params

    !> Values of a model. The density parameters have no unit.
    type, bind(c) :: cosmo_model_values
        real(c_double) :: h0, om0, ode0, ogamma0, onu0, or0, ok0
        integer(c_int32_t) :: flat
    end type cosmo_model_values

    !> Model parameters. h0 is in km/s/Mpc, t_cmb0 in K. Set h0 and om0.
    type, bind(c) :: cosmo_params_f32
        real(c_float) :: h0 = 0
        real(c_float) :: om0 = 0
        real(c_float) :: ode0 = 0
        real(c_float) :: t_cmb0 = 0
        real(c_float) :: n_eff = 3.04_c_float
        real(c_float) :: w0 = -1
        real(c_float) :: wa = 0
        integer(c_int32_t) :: kind = COSMO_FLAT
        integer(c_int32_t) :: dark_energy = COSMO_DE_LAMBDA
    end type cosmo_params_f32

    !> Values of a model. The density parameters have no unit.
    type, bind(c) :: cosmo_model_values_f32
        real(c_float) :: h0, om0, ode0, ogamma0, onu0, or0, ok0
        integer(c_int32_t) :: flat
    end type cosmo_model_values_f32

    public :: cosmo_params, cosmo_params_f32, cosmo_model_values, cosmo_model_values_f32
    public :: cosmo_error_kind, cosmo_error_kind_name, cosmo_status_name, cosmo_version
    public :: cosmo_detail_field, cosmo_detail_reason
    public :: e_function
    public :: inv_e_function
    public :: hubble_parameter
    public :: comoving_distance
    public :: luminosity_distance
    public :: angular_diameter_distance
    public :: omega_matter
    public :: omega_dark_energy
    public :: omega_photon
    public :: omega_neutrino
    public :: omega_curvature
    public :: dark_energy_density_scale
    public :: dark_energy_w
    public :: critical_density
    public :: lookback_time
    public :: age
    public :: transverse_comoving_distance
    public :: comoving_volume
    public :: differential_comoving_volume
    public :: distance_modulus
    public :: proper_kpc_per_arcmin
    public :: comoving_kpc_per_arcmin
    public :: growth_factor
    public :: growth_rate
    public :: particle_horizon
    public :: redshift_at_comoving_distance
    public :: redshift_at_luminosity_distance
    public :: redshift_at_distance_modulus
    public :: redshift_at_lookback_time
    public :: redshift_at_age
    public :: hubble_time
    public :: hubble_distance
    public :: comoving_distance_between
    public :: angular_diameter_distance_between
    public :: comoving_volume_between
    public :: sound_horizon
    public :: power_spectrum_eh98
    public :: sigma8_from_amplitude
    public :: amplitude_from_sigma8
    public :: transfer_eh98
    public :: transfer_eh98_nowiggle
    public :: recombination_redshift_hs96
    public :: drag_redshift_eh98
    public :: model_values

    interface e_function
        module procedure e_function_f64, e_function_f32
    end interface e_function
    interface inv_e_function
        module procedure inv_e_function_f64, inv_e_function_f32
    end interface inv_e_function
    interface hubble_parameter
        module procedure hubble_parameter_f64, hubble_parameter_f32
    end interface hubble_parameter
    interface comoving_distance
        module procedure comoving_distance_f64, comoving_distance_f32
    end interface comoving_distance
    interface luminosity_distance
        module procedure luminosity_distance_f64, luminosity_distance_f32
    end interface luminosity_distance
    interface angular_diameter_distance
        module procedure angular_diameter_distance_f64, angular_diameter_distance_f32
    end interface angular_diameter_distance
    interface omega_matter
        module procedure omega_matter_f64, omega_matter_f32
    end interface omega_matter
    interface omega_dark_energy
        module procedure omega_dark_energy_f64, omega_dark_energy_f32
    end interface omega_dark_energy
    interface omega_photon
        module procedure omega_photon_f64, omega_photon_f32
    end interface omega_photon
    interface omega_neutrino
        module procedure omega_neutrino_f64, omega_neutrino_f32
    end interface omega_neutrino
    interface omega_curvature
        module procedure omega_curvature_f64, omega_curvature_f32
    end interface omega_curvature
    interface dark_energy_density_scale
        module procedure dark_energy_density_scale_f64, dark_energy_density_scale_f32
    end interface dark_energy_density_scale
    interface dark_energy_w
        module procedure dark_energy_w_f64, dark_energy_w_f32
    end interface dark_energy_w
    interface critical_density
        module procedure critical_density_f64, critical_density_f32
    end interface critical_density
    interface lookback_time
        module procedure lookback_time_f64, lookback_time_f32
    end interface lookback_time
    interface age
        module procedure age_f64, age_f32
    end interface age
    interface transverse_comoving_distance
        module procedure transverse_comoving_distance_f64, transverse_comoving_distance_f32
    end interface transverse_comoving_distance
    interface comoving_volume
        module procedure comoving_volume_f64, comoving_volume_f32
    end interface comoving_volume
    interface differential_comoving_volume
        module procedure differential_comoving_volume_f64, differential_comoving_volume_f32
    end interface differential_comoving_volume
    interface distance_modulus
        module procedure distance_modulus_f64, distance_modulus_f32
    end interface distance_modulus
    interface proper_kpc_per_arcmin
        module procedure proper_kpc_per_arcmin_f64, proper_kpc_per_arcmin_f32
    end interface proper_kpc_per_arcmin
    interface comoving_kpc_per_arcmin
        module procedure comoving_kpc_per_arcmin_f64, comoving_kpc_per_arcmin_f32
    end interface comoving_kpc_per_arcmin
    interface growth_factor
        module procedure growth_factor_f64, growth_factor_f32
    end interface growth_factor
    interface growth_rate
        module procedure growth_rate_f64, growth_rate_f32
    end interface growth_rate
    interface particle_horizon
        module procedure particle_horizon_f64, particle_horizon_f32
    end interface particle_horizon
    interface redshift_at_comoving_distance
        module procedure redshift_at_comoving_distance_f64, redshift_at_comoving_distance_f32
    end interface redshift_at_comoving_distance
    interface redshift_at_luminosity_distance
        module procedure redshift_at_luminosity_distance_f64, redshift_at_luminosity_distance_f32
    end interface redshift_at_luminosity_distance
    interface redshift_at_distance_modulus
        module procedure redshift_at_distance_modulus_f64, redshift_at_distance_modulus_f32
    end interface redshift_at_distance_modulus
    interface redshift_at_lookback_time
        module procedure redshift_at_lookback_time_f64, redshift_at_lookback_time_f32
    end interface redshift_at_lookback_time
    interface redshift_at_age
        module procedure redshift_at_age_f64, redshift_at_age_f32
    end interface redshift_at_age
    interface hubble_time
        module procedure hubble_time_f64, hubble_time_f32
    end interface hubble_time
    interface hubble_distance
        module procedure hubble_distance_f64, hubble_distance_f32
    end interface hubble_distance
    interface comoving_distance_between
        module procedure comoving_distance_between_f64, comoving_distance_between_f32
    end interface comoving_distance_between
    interface angular_diameter_distance_between
        module procedure angular_diameter_distance_between_f64, angular_diameter_distance_between_f32
    end interface angular_diameter_distance_between
    interface comoving_volume_between
        module procedure comoving_volume_between_f64, comoving_volume_between_f32
    end interface comoving_volume_between
    interface sound_horizon
        module procedure sound_horizon_f64, sound_horizon_f32
    end interface sound_horizon
    interface power_spectrum_eh98
        module procedure power_spectrum_eh98_f64, power_spectrum_eh98_f32
    end interface power_spectrum_eh98
    interface sigma8_from_amplitude
        module procedure sigma8_from_amplitude_f64, sigma8_from_amplitude_f32
    end interface sigma8_from_amplitude
    interface amplitude_from_sigma8
        module procedure amplitude_from_sigma8_f64, amplitude_from_sigma8_f32
    end interface amplitude_from_sigma8
    interface transfer_eh98
        module procedure transfer_eh98_f64, transfer_eh98_f32
    end interface transfer_eh98
    interface transfer_eh98_nowiggle
        module procedure transfer_eh98_nowiggle_f64, transfer_eh98_nowiggle_f32
    end interface transfer_eh98_nowiggle
    interface recombination_redshift_hs96
        module procedure recombination_redshift_hs96_f64, recombination_redshift_hs96_f32
    end interface recombination_redshift_hs96
    interface drag_redshift_eh98
        module procedure drag_redshift_eh98_f64, drag_redshift_eh98_f32
    end interface drag_redshift_eh98
    interface model_values
        module procedure model_values_f64, model_values_f32
    end interface model_values

    interface
    function c_e_function(params, z, out, detail) &
            bind(c, name="rm_cosmo_e_function") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_e_function_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_e_function_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_inv_e_function(params, z, out, detail) &
            bind(c, name="rm_cosmo_inv_e_function") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_inv_e_function_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_inv_e_function_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_hubble_parameter(params, z, out, detail) &
            bind(c, name="rm_cosmo_hubble_parameter") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_hubble_parameter_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_hubble_parameter_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_comoving_distance(params, z, out, detail) &
            bind(c, name="rm_cosmo_comoving_distance") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_comoving_distance_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_comoving_distance_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_luminosity_distance(params, z, out, detail) &
            bind(c, name="rm_cosmo_luminosity_distance") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_luminosity_distance_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_luminosity_distance_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_angular_diameter_distance(params, z, out, detail) &
            bind(c, name="rm_cosmo_angular_diameter_distance") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_angular_diameter_distance_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_angular_diameter_distance_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_omega_matter(params, z, out, detail) &
            bind(c, name="rm_cosmo_omega_matter") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_omega_matter_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_omega_matter_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_omega_dark_energy(params, z, out, detail) &
            bind(c, name="rm_cosmo_omega_dark_energy") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_omega_dark_energy_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_omega_dark_energy_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_omega_photon(params, z, out, detail) &
            bind(c, name="rm_cosmo_omega_photon") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_omega_photon_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_omega_photon_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_omega_neutrino(params, z, out, detail) &
            bind(c, name="rm_cosmo_omega_neutrino") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_omega_neutrino_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_omega_neutrino_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_omega_curvature(params, z, out, detail) &
            bind(c, name="rm_cosmo_omega_curvature") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_omega_curvature_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_omega_curvature_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_dark_energy_density_scale(params, z, out, detail) &
            bind(c, name="rm_cosmo_dark_energy_density_scale") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_dark_energy_density_scale_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_dark_energy_density_scale_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_dark_energy_w(params, z, out, detail) &
            bind(c, name="rm_cosmo_dark_energy_w") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_dark_energy_w_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_dark_energy_w_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_critical_density(params, z, out, detail) &
            bind(c, name="rm_cosmo_critical_density") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_critical_density_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_critical_density_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_lookback_time(params, z, out, detail) &
            bind(c, name="rm_cosmo_lookback_time") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_lookback_time_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_lookback_time_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_age(params, z, out, detail) &
            bind(c, name="rm_cosmo_age") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_age_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_age_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_transverse_comoving_distance(params, z, out, detail) &
            bind(c, name="rm_cosmo_transverse_comoving_distance") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_transverse_comoving_distance_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_transverse_comoving_distance_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_comoving_volume(params, z, out, detail) &
            bind(c, name="rm_cosmo_comoving_volume") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_comoving_volume_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_comoving_volume_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_differential_comoving_volume(params, z, out, detail) &
            bind(c, name="rm_cosmo_differential_comoving_volume") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_differential_comoving_volume_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_differential_comoving_volume_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_distance_modulus(params, z, out, detail) &
            bind(c, name="rm_cosmo_distance_modulus") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_distance_modulus_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_distance_modulus_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_proper_kpc_per_arcmin(params, z, out, detail) &
            bind(c, name="rm_cosmo_proper_kpc_per_arcmin") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_proper_kpc_per_arcmin_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_proper_kpc_per_arcmin_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_comoving_kpc_per_arcmin(params, z, out, detail) &
            bind(c, name="rm_cosmo_comoving_kpc_per_arcmin") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_comoving_kpc_per_arcmin_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_comoving_kpc_per_arcmin_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_growth_factor(params, z, out, detail) &
            bind(c, name="rm_cosmo_growth_factor") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_growth_factor_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_growth_factor_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_growth_rate(params, z, out, detail) &
            bind(c, name="rm_cosmo_growth_rate") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_growth_rate_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_growth_rate_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_particle_horizon(params, z, out, detail) &
            bind(c, name="rm_cosmo_particle_horizon") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_particle_horizon_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_particle_horizon_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_redshift_at_comoving_distance(params, value, out, detail) &
            bind(c, name="rm_cosmo_redshift_at_comoving_distance") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: value
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_redshift_at_comoving_distance_f32(params, value, out, detail) &
            bind(c, name="rm_cosmo_redshift_at_comoving_distance_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: value
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_redshift_at_luminosity_distance(params, value, out, detail) &
            bind(c, name="rm_cosmo_redshift_at_luminosity_distance") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: value
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_redshift_at_luminosity_distance_f32(params, value, out, detail) &
            bind(c, name="rm_cosmo_redshift_at_luminosity_distance_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: value
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_redshift_at_distance_modulus(params, value, out, detail) &
            bind(c, name="rm_cosmo_redshift_at_distance_modulus") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: value
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_redshift_at_distance_modulus_f32(params, value, out, detail) &
            bind(c, name="rm_cosmo_redshift_at_distance_modulus_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: value
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_redshift_at_lookback_time(params, value, out, detail) &
            bind(c, name="rm_cosmo_redshift_at_lookback_time") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: value
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_redshift_at_lookback_time_f32(params, value, out, detail) &
            bind(c, name="rm_cosmo_redshift_at_lookback_time_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: value
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_redshift_at_age(params, value, out, detail) &
            bind(c, name="rm_cosmo_redshift_at_age") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: value
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_redshift_at_age_f32(params, value, out, detail) &
            bind(c, name="rm_cosmo_redshift_at_age_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: value
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_hubble_time(params, out, detail) &
            bind(c, name="rm_cosmo_hubble_time") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_hubble_time_f32(params, out, detail) &
            bind(c, name="rm_cosmo_hubble_time_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_hubble_distance(params, out, detail) &
            bind(c, name="rm_cosmo_hubble_distance") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_hubble_distance_f32(params, out, detail) &
            bind(c, name="rm_cosmo_hubble_distance_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_comoving_distance_between(params, z1, z2, out, detail) &
            bind(c, name="rm_cosmo_comoving_distance_between") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z1
        real(c_double), value :: z2
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_comoving_distance_between_f32(params, z1, z2, out, detail) &
            bind(c, name="rm_cosmo_comoving_distance_between_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z1
        real(c_float), value :: z2
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_angular_diameter_distance_between(params, z1, z2, out, detail) &
            bind(c, name="rm_cosmo_angular_diameter_distance_between") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z1
        real(c_double), value :: z2
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_angular_diameter_distance_between_f32(params, z1, z2, out, detail) &
            bind(c, name="rm_cosmo_angular_diameter_distance_between_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z1
        real(c_float), value :: z2
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_comoving_volume_between(params, z1, z2, out, detail) &
            bind(c, name="rm_cosmo_comoving_volume_between") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z1
        real(c_double), value :: z2
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_comoving_volume_between_f32(params, z1, z2, out, detail) &
            bind(c, name="rm_cosmo_comoving_volume_between_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z1
        real(c_float), value :: z2
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_sound_horizon(params, ob0, z, out, detail) &
            bind(c, name="rm_cosmo_sound_horizon") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: ob0
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_sound_horizon_f32(params, ob0, z, out, detail) &
            bind(c, name="rm_cosmo_sound_horizon_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: ob0
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_power_spectrum_eh98(params, k, z, n_s, amplitude, omega_b, t_cmb, out, detail) &
            bind(c, name="rm_cosmo_power_spectrum_eh98") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: k
        real(c_double), value :: z
        real(c_double), value :: n_s
        real(c_double), value :: amplitude
        real(c_double), value :: omega_b
        real(c_double), value :: t_cmb
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_power_spectrum_eh98_f32(params, k, z, n_s, amplitude, omega_b, t_cmb, out, detail) &
            bind(c, name="rm_cosmo_power_spectrum_eh98_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: k
        real(c_float), value :: z
        real(c_float), value :: n_s
        real(c_float), value :: amplitude
        real(c_float), value :: omega_b
        real(c_float), value :: t_cmb
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_sigma8_from_amplitude(params, n_s, amplitude, omega_b, t_cmb, out, detail) &
            bind(c, name="rm_cosmo_sigma8_from_amplitude") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: n_s
        real(c_double), value :: amplitude
        real(c_double), value :: omega_b
        real(c_double), value :: t_cmb
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_sigma8_from_amplitude_f32(params, n_s, amplitude, omega_b, t_cmb, out, detail) &
            bind(c, name="rm_cosmo_sigma8_from_amplitude_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: n_s
        real(c_float), value :: amplitude
        real(c_float), value :: omega_b
        real(c_float), value :: t_cmb
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_amplitude_from_sigma8(params, n_s, sigma8, omega_b, t_cmb, out, detail) &
            bind(c, name="rm_cosmo_amplitude_from_sigma8") result(code)
        import :: c_int32_t, c_double, cosmo_params, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: n_s
        real(c_double), value :: sigma8
        real(c_double), value :: omega_b
        real(c_double), value :: t_cmb
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_amplitude_from_sigma8_f32(params, n_s, sigma8, omega_b, t_cmb, out, detail) &
            bind(c, name="rm_cosmo_amplitude_from_sigma8_f32") result(code)
        import :: c_int32_t, c_float, cosmo_params_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: n_s
        real(c_float), value :: sigma8
        real(c_float), value :: omega_b
        real(c_float), value :: t_cmb
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_transfer_eh98(k, omega_m, omega_b, h, t_cmb, out, detail) &
            bind(c, name="rm_cosmo_transfer_eh98") result(code)
        import :: c_int32_t, c_double, cosmo_error_detail
        real(c_double), value :: k
        real(c_double), value :: omega_m
        real(c_double), value :: omega_b
        real(c_double), value :: h
        real(c_double), value :: t_cmb
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_transfer_eh98_f32(k, omega_m, omega_b, h, t_cmb, out, detail) &
            bind(c, name="rm_cosmo_transfer_eh98_f32") result(code)
        import :: c_int32_t, c_float, cosmo_error_detail
        real(c_float), value :: k
        real(c_float), value :: omega_m
        real(c_float), value :: omega_b
        real(c_float), value :: h
        real(c_float), value :: t_cmb
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_transfer_eh98_nowiggle(k, omega_m, omega_b, h, t_cmb, out, detail) &
            bind(c, name="rm_cosmo_transfer_eh98_nowiggle") result(code)
        import :: c_int32_t, c_double, cosmo_error_detail
        real(c_double), value :: k
        real(c_double), value :: omega_m
        real(c_double), value :: omega_b
        real(c_double), value :: h
        real(c_double), value :: t_cmb
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_transfer_eh98_nowiggle_f32(k, omega_m, omega_b, h, t_cmb, out, detail) &
            bind(c, name="rm_cosmo_transfer_eh98_nowiggle_f32") result(code)
        import :: c_int32_t, c_float, cosmo_error_detail
        real(c_float), value :: k
        real(c_float), value :: omega_m
        real(c_float), value :: omega_b
        real(c_float), value :: h
        real(c_float), value :: t_cmb
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_recombination_redshift_hs96(baryon_h2, matter_h2, out, detail) &
            bind(c, name="rm_cosmo_recombination_redshift_hs96") result(code)
        import :: c_int32_t, c_double, cosmo_error_detail
        real(c_double), value :: baryon_h2
        real(c_double), value :: matter_h2
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_recombination_redshift_hs96_f32(baryon_h2, matter_h2, out, detail) &
            bind(c, name="rm_cosmo_recombination_redshift_hs96_f32") result(code)
        import :: c_int32_t, c_float, cosmo_error_detail
        real(c_float), value :: baryon_h2
        real(c_float), value :: matter_h2
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_drag_redshift_eh98(baryon_h2, matter_h2, out, detail) &
            bind(c, name="rm_cosmo_drag_redshift_eh98") result(code)
        import :: c_int32_t, c_double, cosmo_error_detail
        real(c_double), value :: baryon_h2
        real(c_double), value :: matter_h2
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_drag_redshift_eh98_f32(baryon_h2, matter_h2, out, detail) &
            bind(c, name="rm_cosmo_drag_redshift_eh98_f32") result(code)
        import :: c_int32_t, c_float, cosmo_error_detail
        real(c_float), value :: baryon_h2
        real(c_float), value :: matter_h2
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_model(params, out, detail) bind(c, name="rm_cosmo_model") result(code)
        import :: c_int32_t, cosmo_params, cosmo_model_values, cosmo_error_detail
        type(cosmo_params), intent(in) :: params
        type(cosmo_model_values), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_model_f32(params, out, detail) bind(c, name="rm_cosmo_model_f32") result(code)
        import :: c_int32_t, cosmo_params_f32, cosmo_model_values_f32, cosmo_error_detail
        type(cosmo_params_f32), intent(in) :: params
        type(cosmo_model_values_f32), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_status_name(code) bind(c, name="rm_cosmo_status_name") result(text)
        import :: c_int32_t, c_ptr
        integer(c_int32_t), value :: code
        type(c_ptr) :: text
    end function

    function c_error_kind_name(code) bind(c, name="rm_cosmo_error_kind_name") result(text)
        import :: c_int32_t, c_ptr
        integer(c_int32_t), value :: code
        type(c_ptr) :: text
    end function

    function c_error_kind(code) bind(c, name="rm_cosmo_error_kind") result(kind)
        import :: c_int32_t
        integer(c_int32_t), value :: code
        integer(c_int32_t) :: kind
    end function

    function c_version() bind(c, name="rm_cosmo_version") result(text)
        import :: c_ptr
        type(c_ptr) :: text
    end function

    pure function c_strlen(text) bind(c, name="strlen") result(length)
        import :: c_ptr, c_size_t
        type(c_ptr), value :: text
        integer(c_size_t) :: length
    end function
    end interface

contains

    !> The kind of a status code: one of the COSMO_ status constants.
    function cosmo_error_kind(code) result(kind)
        integer, intent(in) :: code
        integer :: kind

        kind = int(c_error_kind(int(code, c_int32_t)))
    end function cosmo_error_kind

    function cosmo_version() result(text)
        character(len=:), allocatable :: text

        text = from_c(c_version())
    end function cosmo_version

    !> The name of the parameter or argument that was rejected.
    function cosmo_detail_field(detail) result(text)
        type(cosmo_error_detail), intent(in) :: detail
        character(len=:), allocatable :: text

        text = from_array(detail%field)
    end function cosmo_detail_field

    !> Why it was rejected.
    function cosmo_detail_reason(detail) result(text)
        type(cosmo_error_detail), intent(in) :: detail
        character(len=:), allocatable :: text

        text = from_array(detail%reason)
    end function cosmo_detail_reason

    function from_array(chars) result(text)
        character(kind=c_char), intent(in) :: chars(:)
        character(len=:), allocatable :: text
        integer :: i

        text = ""
        do i = 1, size(chars)
            if (chars(i) == c_null_char) exit
            text = text // chars(i)
        end do
    end function from_array

    function from_c(pointer) result(text)
        type(c_ptr), intent(in) :: pointer
        character(len=:), allocatable :: text
        character(kind=c_char), pointer :: chars(:)

        call c_f_pointer(pointer, chars, [c_strlen(pointer)])
        text = from_array(chars)
    end function from_c

    function cosmo_status_name(code) result(name)
        integer, intent(in) :: code
        character(len=:), allocatable :: name

        name = from_c(c_status_name(int(code, c_int32_t)))
    end function cosmo_status_name

    function cosmo_error_kind_name(code) result(name)
        integer, intent(in) :: code
        character(len=:), allocatable :: name

        name = from_c(c_error_kind_name(int(code, c_int32_t)))
    end function cosmo_error_kind_name

    function e_function_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_e_function(params, z, out, detail)
        if (present(status)) status = int(code)
    end function e_function_f64

    function e_function_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_e_function_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function e_function_f32

    function inv_e_function_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_inv_e_function(params, z, out, detail)
        if (present(status)) status = int(code)
    end function inv_e_function_f64

    function inv_e_function_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_inv_e_function_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function inv_e_function_f32

    function hubble_parameter_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_hubble_parameter(params, z, out, detail)
        if (present(status)) status = int(code)
    end function hubble_parameter_f64

    function hubble_parameter_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_hubble_parameter_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function hubble_parameter_f32

    function comoving_distance_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_comoving_distance(params, z, out, detail)
        if (present(status)) status = int(code)
    end function comoving_distance_f64

    function comoving_distance_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_comoving_distance_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function comoving_distance_f32

    function luminosity_distance_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_luminosity_distance(params, z, out, detail)
        if (present(status)) status = int(code)
    end function luminosity_distance_f64

    function luminosity_distance_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_luminosity_distance_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function luminosity_distance_f32

    function angular_diameter_distance_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_angular_diameter_distance(params, z, out, detail)
        if (present(status)) status = int(code)
    end function angular_diameter_distance_f64

    function angular_diameter_distance_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_angular_diameter_distance_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function angular_diameter_distance_f32

    function omega_matter_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_omega_matter(params, z, out, detail)
        if (present(status)) status = int(code)
    end function omega_matter_f64

    function omega_matter_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_omega_matter_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function omega_matter_f32

    function omega_dark_energy_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_omega_dark_energy(params, z, out, detail)
        if (present(status)) status = int(code)
    end function omega_dark_energy_f64

    function omega_dark_energy_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_omega_dark_energy_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function omega_dark_energy_f32

    function omega_photon_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_omega_photon(params, z, out, detail)
        if (present(status)) status = int(code)
    end function omega_photon_f64

    function omega_photon_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_omega_photon_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function omega_photon_f32

    function omega_neutrino_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_omega_neutrino(params, z, out, detail)
        if (present(status)) status = int(code)
    end function omega_neutrino_f64

    function omega_neutrino_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_omega_neutrino_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function omega_neutrino_f32

    function omega_curvature_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_omega_curvature(params, z, out, detail)
        if (present(status)) status = int(code)
    end function omega_curvature_f64

    function omega_curvature_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_omega_curvature_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function omega_curvature_f32

    function dark_energy_density_scale_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_dark_energy_density_scale(params, z, out, detail)
        if (present(status)) status = int(code)
    end function dark_energy_density_scale_f64

    function dark_energy_density_scale_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_dark_energy_density_scale_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function dark_energy_density_scale_f32

    function dark_energy_w_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_dark_energy_w(params, z, out, detail)
        if (present(status)) status = int(code)
    end function dark_energy_w_f64

    function dark_energy_w_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_dark_energy_w_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function dark_energy_w_f32

    function critical_density_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_critical_density(params, z, out, detail)
        if (present(status)) status = int(code)
    end function critical_density_f64

    function critical_density_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_critical_density_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function critical_density_f32

    function lookback_time_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_lookback_time(params, z, out, detail)
        if (present(status)) status = int(code)
    end function lookback_time_f64

    function lookback_time_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_lookback_time_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function lookback_time_f32

    function age_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_age(params, z, out, detail)
        if (present(status)) status = int(code)
    end function age_f64

    function age_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_age_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function age_f32

    function transverse_comoving_distance_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_transverse_comoving_distance(params, z, out, detail)
        if (present(status)) status = int(code)
    end function transverse_comoving_distance_f64

    function transverse_comoving_distance_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_transverse_comoving_distance_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function transverse_comoving_distance_f32

    function comoving_volume_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_comoving_volume(params, z, out, detail)
        if (present(status)) status = int(code)
    end function comoving_volume_f64

    function comoving_volume_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_comoving_volume_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function comoving_volume_f32

    function differential_comoving_volume_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_differential_comoving_volume(params, z, out, detail)
        if (present(status)) status = int(code)
    end function differential_comoving_volume_f64

    function differential_comoving_volume_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_differential_comoving_volume_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function differential_comoving_volume_f32

    function distance_modulus_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_distance_modulus(params, z, out, detail)
        if (present(status)) status = int(code)
    end function distance_modulus_f64

    function distance_modulus_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_distance_modulus_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function distance_modulus_f32

    function proper_kpc_per_arcmin_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_proper_kpc_per_arcmin(params, z, out, detail)
        if (present(status)) status = int(code)
    end function proper_kpc_per_arcmin_f64

    function proper_kpc_per_arcmin_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_proper_kpc_per_arcmin_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function proper_kpc_per_arcmin_f32

    function comoving_kpc_per_arcmin_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_comoving_kpc_per_arcmin(params, z, out, detail)
        if (present(status)) status = int(code)
    end function comoving_kpc_per_arcmin_f64

    function comoving_kpc_per_arcmin_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_comoving_kpc_per_arcmin_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function comoving_kpc_per_arcmin_f32

    function growth_factor_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_growth_factor(params, z, out, detail)
        if (present(status)) status = int(code)
    end function growth_factor_f64

    function growth_factor_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_growth_factor_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function growth_factor_f32

    function growth_rate_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_growth_rate(params, z, out, detail)
        if (present(status)) status = int(code)
    end function growth_rate_f64

    function growth_rate_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_growth_rate_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function growth_rate_f32

    function particle_horizon_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_particle_horizon(params, z, out, detail)
        if (present(status)) status = int(code)
    end function particle_horizon_f64

    function particle_horizon_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_particle_horizon_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function particle_horizon_f32

    function redshift_at_comoving_distance_f64(params, value, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: value
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_redshift_at_comoving_distance(params, value, out, detail)
        if (present(status)) status = int(code)
    end function redshift_at_comoving_distance_f64

    function redshift_at_comoving_distance_f32(params, value, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: value
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_redshift_at_comoving_distance_f32(params, value, out, detail)
        if (present(status)) status = int(code)
    end function redshift_at_comoving_distance_f32

    function redshift_at_luminosity_distance_f64(params, value, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: value
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_redshift_at_luminosity_distance(params, value, out, detail)
        if (present(status)) status = int(code)
    end function redshift_at_luminosity_distance_f64

    function redshift_at_luminosity_distance_f32(params, value, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: value
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_redshift_at_luminosity_distance_f32(params, value, out, detail)
        if (present(status)) status = int(code)
    end function redshift_at_luminosity_distance_f32

    function redshift_at_distance_modulus_f64(params, value, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: value
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_redshift_at_distance_modulus(params, value, out, detail)
        if (present(status)) status = int(code)
    end function redshift_at_distance_modulus_f64

    function redshift_at_distance_modulus_f32(params, value, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: value
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_redshift_at_distance_modulus_f32(params, value, out, detail)
        if (present(status)) status = int(code)
    end function redshift_at_distance_modulus_f32

    function redshift_at_lookback_time_f64(params, value, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: value
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_redshift_at_lookback_time(params, value, out, detail)
        if (present(status)) status = int(code)
    end function redshift_at_lookback_time_f64

    function redshift_at_lookback_time_f32(params, value, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: value
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_redshift_at_lookback_time_f32(params, value, out, detail)
        if (present(status)) status = int(code)
    end function redshift_at_lookback_time_f32

    function redshift_at_age_f64(params, value, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: value
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_redshift_at_age(params, value, out, detail)
        if (present(status)) status = int(code)
    end function redshift_at_age_f64

    function redshift_at_age_f32(params, value, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: value
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_redshift_at_age_f32(params, value, out, detail)
        if (present(status)) status = int(code)
    end function redshift_at_age_f32

    function hubble_time_f64(params, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_hubble_time(params, out, detail)
        if (present(status)) status = int(code)
    end function hubble_time_f64

    function hubble_time_f32(params, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_hubble_time_f32(params, out, detail)
        if (present(status)) status = int(code)
    end function hubble_time_f32

    function hubble_distance_f64(params, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_hubble_distance(params, out, detail)
        if (present(status)) status = int(code)
    end function hubble_distance_f64

    function hubble_distance_f32(params, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_hubble_distance_f32(params, out, detail)
        if (present(status)) status = int(code)
    end function hubble_distance_f32

    function comoving_distance_between_f64(params, z1, z2, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z1
        real(c_double), intent(in) :: z2
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_comoving_distance_between(params, z1, z2, out, detail)
        if (present(status)) status = int(code)
    end function comoving_distance_between_f64

    function comoving_distance_between_f32(params, z1, z2, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z1
        real(c_float), intent(in) :: z2
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_comoving_distance_between_f32(params, z1, z2, out, detail)
        if (present(status)) status = int(code)
    end function comoving_distance_between_f32

    function angular_diameter_distance_between_f64(params, z1, z2, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z1
        real(c_double), intent(in) :: z2
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_angular_diameter_distance_between(params, z1, z2, out, detail)
        if (present(status)) status = int(code)
    end function angular_diameter_distance_between_f64

    function angular_diameter_distance_between_f32(params, z1, z2, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z1
        real(c_float), intent(in) :: z2
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_angular_diameter_distance_between_f32(params, z1, z2, out, detail)
        if (present(status)) status = int(code)
    end function angular_diameter_distance_between_f32

    function comoving_volume_between_f64(params, z1, z2, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z1
        real(c_double), intent(in) :: z2
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_comoving_volume_between(params, z1, z2, out, detail)
        if (present(status)) status = int(code)
    end function comoving_volume_between_f64

    function comoving_volume_between_f32(params, z1, z2, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z1
        real(c_float), intent(in) :: z2
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_comoving_volume_between_f32(params, z1, z2, out, detail)
        if (present(status)) status = int(code)
    end function comoving_volume_between_f32

    function sound_horizon_f64(params, ob0, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: ob0
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_sound_horizon(params, ob0, z, out, detail)
        if (present(status)) status = int(code)
    end function sound_horizon_f64

    function sound_horizon_f32(params, ob0, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: ob0
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_sound_horizon_f32(params, ob0, z, out, detail)
        if (present(status)) status = int(code)
    end function sound_horizon_f32

    function power_spectrum_eh98_f64(params, k, z, n_s, amplitude, omega_b, t_cmb, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: k
        real(c_double), intent(in) :: z
        real(c_double), intent(in) :: n_s
        real(c_double), intent(in) :: amplitude
        real(c_double), intent(in) :: omega_b
        real(c_double), intent(in) :: t_cmb
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_power_spectrum_eh98(params, k, z, n_s, amplitude, omega_b, t_cmb, out, detail)
        if (present(status)) status = int(code)
    end function power_spectrum_eh98_f64

    function power_spectrum_eh98_f32(params, k, z, n_s, amplitude, omega_b, t_cmb, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: k
        real(c_float), intent(in) :: z
        real(c_float), intent(in) :: n_s
        real(c_float), intent(in) :: amplitude
        real(c_float), intent(in) :: omega_b
        real(c_float), intent(in) :: t_cmb
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_power_spectrum_eh98_f32(params, k, z, n_s, amplitude, omega_b, t_cmb, out, detail)
        if (present(status)) status = int(code)
    end function power_spectrum_eh98_f32

    function sigma8_from_amplitude_f64(params, n_s, amplitude, omega_b, t_cmb, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: n_s
        real(c_double), intent(in) :: amplitude
        real(c_double), intent(in) :: omega_b
        real(c_double), intent(in) :: t_cmb
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_sigma8_from_amplitude(params, n_s, amplitude, omega_b, t_cmb, out, detail)
        if (present(status)) status = int(code)
    end function sigma8_from_amplitude_f64

    function sigma8_from_amplitude_f32(params, n_s, amplitude, omega_b, t_cmb, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: n_s
        real(c_float), intent(in) :: amplitude
        real(c_float), intent(in) :: omega_b
        real(c_float), intent(in) :: t_cmb
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_sigma8_from_amplitude_f32(params, n_s, amplitude, omega_b, t_cmb, out, detail)
        if (present(status)) status = int(code)
    end function sigma8_from_amplitude_f32

    function amplitude_from_sigma8_f64(params, n_s, sigma8, omega_b, t_cmb, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: n_s
        real(c_double), intent(in) :: sigma8
        real(c_double), intent(in) :: omega_b
        real(c_double), intent(in) :: t_cmb
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_amplitude_from_sigma8(params, n_s, sigma8, omega_b, t_cmb, out, detail)
        if (present(status)) status = int(code)
    end function amplitude_from_sigma8_f64

    function amplitude_from_sigma8_f32(params, n_s, sigma8, omega_b, t_cmb, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: n_s
        real(c_float), intent(in) :: sigma8
        real(c_float), intent(in) :: omega_b
        real(c_float), intent(in) :: t_cmb
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_amplitude_from_sigma8_f32(params, n_s, sigma8, omega_b, t_cmb, out, detail)
        if (present(status)) status = int(code)
    end function amplitude_from_sigma8_f32

    function transfer_eh98_f64(k, omega_m, omega_b, h, t_cmb, status, detail) result(out)
        real(c_double), intent(in) :: k
        real(c_double), intent(in) :: omega_m
        real(c_double), intent(in) :: omega_b
        real(c_double), intent(in) :: h
        real(c_double), intent(in) :: t_cmb
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_transfer_eh98(k, omega_m, omega_b, h, t_cmb, out, detail)
        if (present(status)) status = int(code)
    end function transfer_eh98_f64

    function transfer_eh98_f32(k, omega_m, omega_b, h, t_cmb, status, detail) result(out)
        real(c_float), intent(in) :: k
        real(c_float), intent(in) :: omega_m
        real(c_float), intent(in) :: omega_b
        real(c_float), intent(in) :: h
        real(c_float), intent(in) :: t_cmb
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_transfer_eh98_f32(k, omega_m, omega_b, h, t_cmb, out, detail)
        if (present(status)) status = int(code)
    end function transfer_eh98_f32

    function transfer_eh98_nowiggle_f64(k, omega_m, omega_b, h, t_cmb, status, detail) result(out)
        real(c_double), intent(in) :: k
        real(c_double), intent(in) :: omega_m
        real(c_double), intent(in) :: omega_b
        real(c_double), intent(in) :: h
        real(c_double), intent(in) :: t_cmb
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_transfer_eh98_nowiggle(k, omega_m, omega_b, h, t_cmb, out, detail)
        if (present(status)) status = int(code)
    end function transfer_eh98_nowiggle_f64

    function transfer_eh98_nowiggle_f32(k, omega_m, omega_b, h, t_cmb, status, detail) result(out)
        real(c_float), intent(in) :: k
        real(c_float), intent(in) :: omega_m
        real(c_float), intent(in) :: omega_b
        real(c_float), intent(in) :: h
        real(c_float), intent(in) :: t_cmb
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_transfer_eh98_nowiggle_f32(k, omega_m, omega_b, h, t_cmb, out, detail)
        if (present(status)) status = int(code)
    end function transfer_eh98_nowiggle_f32

    function recombination_redshift_hs96_f64(baryon_h2, matter_h2, status, detail) result(out)
        real(c_double), intent(in) :: baryon_h2
        real(c_double), intent(in) :: matter_h2
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_recombination_redshift_hs96(baryon_h2, matter_h2, out, detail)
        if (present(status)) status = int(code)
    end function recombination_redshift_hs96_f64

    function recombination_redshift_hs96_f32(baryon_h2, matter_h2, status, detail) result(out)
        real(c_float), intent(in) :: baryon_h2
        real(c_float), intent(in) :: matter_h2
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_recombination_redshift_hs96_f32(baryon_h2, matter_h2, out, detail)
        if (present(status)) status = int(code)
    end function recombination_redshift_hs96_f32

    function drag_redshift_eh98_f64(baryon_h2, matter_h2, status, detail) result(out)
        real(c_double), intent(in) :: baryon_h2
        real(c_double), intent(in) :: matter_h2
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_drag_redshift_eh98(baryon_h2, matter_h2, out, detail)
        if (present(status)) status = int(code)
    end function drag_redshift_eh98_f64

    function drag_redshift_eh98_f32(baryon_h2, matter_h2, status, detail) result(out)
        real(c_float), intent(in) :: baryon_h2
        real(c_float), intent(in) :: matter_h2
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_drag_redshift_eh98_f32(baryon_h2, matter_h2, out, detail)
        if (present(status)) status = int(code)
    end function drag_redshift_eh98_f32

    function model_values_f64(params, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        type(cosmo_model_values) :: out
        integer(c_int32_t) :: code

        out%h0 = ieee_value(out%h0, ieee_quiet_nan)
        out%om0 = ieee_value(out%om0, ieee_quiet_nan)
        out%ode0 = ieee_value(out%ode0, ieee_quiet_nan)
        out%ogamma0 = ieee_value(out%ogamma0, ieee_quiet_nan)
        out%onu0 = ieee_value(out%onu0, ieee_quiet_nan)
        out%or0 = ieee_value(out%or0, ieee_quiet_nan)
        out%ok0 = ieee_value(out%ok0, ieee_quiet_nan)
        out%flat = 0
        code = c_model(params, out, detail)
        if (present(status)) status = int(code)
    end function model_values_f64

    function model_values_f32(params, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        type(cosmo_model_values_f32) :: out
        integer(c_int32_t) :: code

        out%h0 = ieee_value(out%h0, ieee_quiet_nan)
        out%om0 = ieee_value(out%om0, ieee_quiet_nan)
        out%ode0 = ieee_value(out%ode0, ieee_quiet_nan)
        out%ogamma0 = ieee_value(out%ogamma0, ieee_quiet_nan)
        out%onu0 = ieee_value(out%onu0, ieee_quiet_nan)
        out%or0 = ieee_value(out%or0, ieee_quiet_nan)
        out%ok0 = ieee_value(out%ok0, ieee_quiet_nan)
        out%flat = 0
        code = c_model_f32(params, out, detail)
        if (present(status)) status = int(code)
    end function model_values_f32

end module ricemath_cosmo
