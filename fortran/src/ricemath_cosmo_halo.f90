!> Named parameter sets, observer conveniences and halo functions over the ricemath-cosmo C library.
!>
!> Each function has an optional status (0 is success) and an optional detail.
!> On an error the result is NaN and the program continues. A key is a text; trailing blanks are ignored.
module ricemath_cosmo_halo
    use, intrinsic :: iso_c_binding, only: c_char, c_double, c_float, c_int32_t, c_null_char, c_size_t
    use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
    use ricemath_cosmo, only: cosmo_params, cosmo_params_f32, cosmo_error_detail
    implicit none
    private

    !> A value of a named set with its upper and lower error.
    type, bind(c), public :: cosmo_set_number
        real(c_double) :: value, err_plus, err_minus
    end type cosmo_set_number

    !> All values of a named set. A value that the set does not give is NaN. ob0 has no unit.
    type, bind(c), public :: cosmo_set_values
        type(cosmo_set_number) :: h0, om0, ode0, ob_h2, oc_h2, n_s, sigma8
        real(c_double) :: t_cmb0, n_eff, sum_m_nu_ev, ob0
    end type cosmo_set_values

    public :: cosmology_set_count, cosmology_set_key, cosmology_set_values, cosmology_set_params
    public :: proper_kpc_per_arcsec
    public :: lookback_time_between
    public :: survey_comoving_volume
    public :: virial_overdensity_bn98
    public :: halo_radius_kpc
    public :: halo_mass_msun
    public :: luminosity_erg_s
    public :: flux_erg_s_cm2
    public :: band_luminosity_erg_s
    public :: nfw_density_msun_kpc3
    public :: nfw_enclosed_mass_msun
    public :: nfw_circular_velocity_km_s
    public :: nfw_potential_km2_s2
    public :: nfw_convert_concentration
    public :: halo_concentration
    public :: halo_multiplicity

    interface proper_kpc_per_arcsec
        module procedure proper_kpc_per_arcsec_f64, proper_kpc_per_arcsec_f32
    end interface proper_kpc_per_arcsec
    interface lookback_time_between
        module procedure lookback_time_between_f64, lookback_time_between_f32
    end interface lookback_time_between
    interface survey_comoving_volume
        module procedure survey_comoving_volume_f64, survey_comoving_volume_f32
    end interface survey_comoving_volume
    interface virial_overdensity_bn98
        module procedure virial_overdensity_bn98_f64, virial_overdensity_bn98_f32
    end interface virial_overdensity_bn98
    interface halo_radius_kpc
        module procedure halo_radius_kpc_f64, halo_radius_kpc_f32
    end interface halo_radius_kpc
    interface halo_mass_msun
        module procedure halo_mass_msun_f64, halo_mass_msun_f32
    end interface halo_mass_msun
    interface luminosity_erg_s
        module procedure luminosity_erg_s_f64
    end interface luminosity_erg_s
    interface flux_erg_s_cm2
        module procedure flux_erg_s_cm2_f64
    end interface flux_erg_s_cm2
    interface band_luminosity_erg_s
        module procedure band_luminosity_erg_s_f64
    end interface band_luminosity_erg_s
    interface nfw_density_msun_kpc3
        module procedure nfw_density_msun_kpc3_f64, nfw_density_msun_kpc3_f32
    end interface nfw_density_msun_kpc3
    interface nfw_enclosed_mass_msun
        module procedure nfw_enclosed_mass_msun_f64, nfw_enclosed_mass_msun_f32
    end interface nfw_enclosed_mass_msun
    interface nfw_circular_velocity_km_s
        module procedure nfw_circular_velocity_km_s_f64, nfw_circular_velocity_km_s_f32
    end interface nfw_circular_velocity_km_s
    interface nfw_potential_km2_s2
        module procedure nfw_potential_km2_s2_f64, nfw_potential_km2_s2_f32
    end interface nfw_potential_km2_s2
    interface nfw_convert_concentration
        module procedure nfw_convert_concentration_f64, nfw_convert_concentration_f32
    end interface nfw_convert_concentration
    interface halo_concentration
        module procedure halo_concentration_f64, halo_concentration_f32
    end interface halo_concentration
    interface halo_multiplicity
        module procedure halo_multiplicity_f64, halo_multiplicity_f32
    end interface halo_multiplicity

    interface
    function c_set_count() bind(c, name="rm_cosmo_set_count") result(n)
        import :: c_size_t
        integer(c_size_t) :: n
    end function

    function c_set_key(index, buffer, capacity) bind(c, name="rm_cosmo_set_key") result(code)
        import :: c_int32_t, c_size_t, c_char
        integer(c_size_t), value :: index
        character(kind=c_char), intent(inout) :: buffer(*)
        integer(c_size_t), value :: capacity
        integer(c_int32_t) :: code
    end function

    function c_set_values_of(key, out, detail) bind(c, name="rm_cosmo_set_values_of") result(code)
        import :: c_int32_t, c_char, cosmo_set_values, cosmo_error_detail
        character(kind=c_char), intent(in) :: key(*)
        type(cosmo_set_values), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_set_params(key, use_radiation, out, detail) bind(c, name="rm_cosmo_set_params") result(code)
        import :: c_int32_t, c_char, cosmo_params, cosmo_error_detail
        character(kind=c_char), intent(in) :: key(*)
        integer(c_int32_t), value :: use_radiation
        type(cosmo_params), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_proper_kpc_per_arcsec(params, z, out, detail) &
            bind(c, name="rm_cosmo_proper_kpc_per_arcsec") result(code)
        import :: c_int32_t, c_double, cosmo_error_detail, cosmo_params
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_proper_kpc_per_arcsec_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_proper_kpc_per_arcsec_f32") result(code)
        import :: c_int32_t, c_float, cosmo_error_detail, cosmo_params_f32
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_lookback_time_between(params, z1, z2, out, detail) &
            bind(c, name="rm_cosmo_lookback_time_between") result(code)
        import :: c_int32_t, c_double, cosmo_error_detail, cosmo_params
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z1
        real(c_double), value :: z2
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_lookback_time_between_f32(params, z1, z2, out, detail) &
            bind(c, name="rm_cosmo_lookback_time_between_f32") result(code)
        import :: c_int32_t, c_float, cosmo_error_detail, cosmo_params_f32
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z1
        real(c_float), value :: z2
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_survey_comoving_volume(params, z1, z2, area_deg2, out, detail) &
            bind(c, name="rm_cosmo_survey_comoving_volume") result(code)
        import :: c_int32_t, c_double, cosmo_error_detail, cosmo_params
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z1
        real(c_double), value :: z2
        real(c_double), value :: area_deg2
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_survey_comoving_volume_f32(params, z1, z2, area_deg2, out, detail) &
            bind(c, name="rm_cosmo_survey_comoving_volume_f32") result(code)
        import :: c_int32_t, c_float, cosmo_error_detail, cosmo_params_f32
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z1
        real(c_float), value :: z2
        real(c_float), value :: area_deg2
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_virial_overdensity_bn98(params, z, out, detail) &
            bind(c, name="rm_cosmo_virial_overdensity_bn98") result(code)
        import :: c_int32_t, c_double, cosmo_error_detail, cosmo_params
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_virial_overdensity_bn98_f32(params, z, out, detail) &
            bind(c, name="rm_cosmo_virial_overdensity_bn98_f32") result(code)
        import :: c_int32_t, c_float, cosmo_error_detail, cosmo_params_f32
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_halo_radius_kpc(params, z, mass_msun, overdensity, out, detail) &
            bind(c, name="rm_cosmo_halo_radius_kpc") result(code)
        import :: c_int32_t, c_double, cosmo_error_detail, cosmo_params
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), value :: mass_msun
        real(c_double), value :: overdensity
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_halo_radius_kpc_f32(params, z, mass_msun, overdensity, out, detail) &
            bind(c, name="rm_cosmo_halo_radius_kpc_f32") result(code)
        import :: c_int32_t, c_float, cosmo_error_detail, cosmo_params_f32
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), value :: mass_msun
        real(c_float), value :: overdensity
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_halo_mass_msun(params, z, radius_kpc, overdensity, out, detail) &
            bind(c, name="rm_cosmo_halo_mass_msun") result(code)
        import :: c_int32_t, c_double, cosmo_error_detail, cosmo_params
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), value :: radius_kpc
        real(c_double), value :: overdensity
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_halo_mass_msun_f32(params, z, radius_kpc, overdensity, out, detail) &
            bind(c, name="rm_cosmo_halo_mass_msun_f32") result(code)
        import :: c_int32_t, c_float, cosmo_error_detail, cosmo_params_f32
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), value :: z
        real(c_float), value :: radius_kpc
        real(c_float), value :: overdensity
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_luminosity_erg_s(params, z, flux_erg_s_cm2, out, detail) &
            bind(c, name="rm_cosmo_luminosity_erg_s") result(code)
        import :: c_int32_t, c_double, cosmo_error_detail, cosmo_params
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), value :: flux_erg_s_cm2
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_flux_erg_s_cm2(params, z, luminosity_erg_s, out, detail) &
            bind(c, name="rm_cosmo_flux_erg_s_cm2") result(code)
        import :: c_int32_t, c_double, cosmo_error_detail, cosmo_params
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), value :: luminosity_erg_s
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_band_luminosity_erg_s(params, z, flux_erg_s_cm2, photon_index, out, detail) &
            bind(c, name="rm_cosmo_band_luminosity_erg_s") result(code)
        import :: c_int32_t, c_double, cosmo_error_detail, cosmo_params
        type(cosmo_params), intent(in) :: params
        real(c_double), value :: z
        real(c_double), value :: flux_erg_s_cm2
        real(c_double), value :: photon_index
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_nfw_density_msun_kpc3(mass_msun, radius_kpc, concentration, r_kpc, out, detail) &
            bind(c, name="rm_cosmo_nfw_density_msun_kpc3") result(code)
        import :: c_int32_t, c_double, cosmo_error_detail
        real(c_double), value :: mass_msun
        real(c_double), value :: radius_kpc
        real(c_double), value :: concentration
        real(c_double), value :: r_kpc
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_nfw_density_msun_kpc3_f32(mass_msun, radius_kpc, concentration, r_kpc, out, detail) &
            bind(c, name="rm_cosmo_nfw_density_msun_kpc3_f32") result(code)
        import :: c_int32_t, c_float, cosmo_error_detail
        real(c_float), value :: mass_msun
        real(c_float), value :: radius_kpc
        real(c_float), value :: concentration
        real(c_float), value :: r_kpc
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_nfw_enclosed_mass_msun(mass_msun, radius_kpc, concentration, r_kpc, out, detail) &
            bind(c, name="rm_cosmo_nfw_enclosed_mass_msun") result(code)
        import :: c_int32_t, c_double, cosmo_error_detail
        real(c_double), value :: mass_msun
        real(c_double), value :: radius_kpc
        real(c_double), value :: concentration
        real(c_double), value :: r_kpc
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_nfw_enclosed_mass_msun_f32(mass_msun, radius_kpc, concentration, r_kpc, out, detail) &
            bind(c, name="rm_cosmo_nfw_enclosed_mass_msun_f32") result(code)
        import :: c_int32_t, c_float, cosmo_error_detail
        real(c_float), value :: mass_msun
        real(c_float), value :: radius_kpc
        real(c_float), value :: concentration
        real(c_float), value :: r_kpc
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_nfw_circular_velocity_km_s(mass_msun, radius_kpc, concentration, r_kpc, out, detail) &
            bind(c, name="rm_cosmo_nfw_circular_velocity_km_s") result(code)
        import :: c_int32_t, c_double, cosmo_error_detail
        real(c_double), value :: mass_msun
        real(c_double), value :: radius_kpc
        real(c_double), value :: concentration
        real(c_double), value :: r_kpc
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_nfw_circular_velocity_km_s_f32(mass_msun, radius_kpc, concentration, r_kpc, out, detail) &
            bind(c, name="rm_cosmo_nfw_circular_velocity_km_s_f32") result(code)
        import :: c_int32_t, c_float, cosmo_error_detail
        real(c_float), value :: mass_msun
        real(c_float), value :: radius_kpc
        real(c_float), value :: concentration
        real(c_float), value :: r_kpc
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_nfw_potential_km2_s2(mass_msun, radius_kpc, concentration, r_kpc, out, detail) &
            bind(c, name="rm_cosmo_nfw_potential_km2_s2") result(code)
        import :: c_int32_t, c_double, cosmo_error_detail
        real(c_double), value :: mass_msun
        real(c_double), value :: radius_kpc
        real(c_double), value :: concentration
        real(c_double), value :: r_kpc
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_nfw_potential_km2_s2_f32(mass_msun, radius_kpc, concentration, r_kpc, out, detail) &
            bind(c, name="rm_cosmo_nfw_potential_km2_s2_f32") result(code)
        import :: c_int32_t, c_float, cosmo_error_detail
        real(c_float), value :: mass_msun
        real(c_float), value :: radius_kpc
        real(c_float), value :: concentration
        real(c_float), value :: r_kpc
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_nfw_convert_concentration(concentration, overdensity_from, overdensity_to, out, detail) &
            bind(c, name="rm_cosmo_nfw_convert_concentration") result(code)
        import :: c_int32_t, c_double, cosmo_error_detail
        real(c_double), value :: concentration
        real(c_double), value :: overdensity_from
        real(c_double), value :: overdensity_to
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_nfw_convert_concentration_f32(concentration, overdensity_from, overdensity_to, out, detail) &
            bind(c, name="rm_cosmo_nfw_convert_concentration_f32") result(code)
        import :: c_int32_t, c_float, cosmo_error_detail
        real(c_float), value :: concentration
        real(c_float), value :: overdensity_from
        real(c_float), value :: overdensity_to
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_halo_concentration(key, mass_msun_per_h, z, out, detail) &
            bind(c, name="rm_cosmo_halo_concentration") result(code)
        import :: c_int32_t, c_double, cosmo_error_detail, c_char
        character(kind=c_char), intent(in) :: key(*)
        real(c_double), value :: mass_msun_per_h
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_halo_concentration_f32(key, mass_msun_per_h, z, out, detail) &
            bind(c, name="rm_cosmo_halo_concentration_f32") result(code)
        import :: c_int32_t, c_float, cosmo_error_detail, c_char
        character(kind=c_char), intent(in) :: key(*)
        real(c_float), value :: mass_msun_per_h
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_halo_multiplicity(key, sigma, z, out, detail) &
            bind(c, name="rm_cosmo_halo_multiplicity") result(code)
        import :: c_int32_t, c_double, cosmo_error_detail, c_char
        character(kind=c_char), intent(in) :: key(*)
        real(c_double), value :: sigma
        real(c_double), value :: z
        real(c_double), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_halo_multiplicity_f32(key, sigma, z, out, detail) &
            bind(c, name="rm_cosmo_halo_multiplicity_f32") result(code)
        import :: c_int32_t, c_float, cosmo_error_detail, c_char
        character(kind=c_char), intent(in) :: key(*)
        real(c_float), value :: sigma
        real(c_float), value :: z
        real(c_float), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    end interface

contains

    !> The number of named parameter sets.
    function cosmology_set_count() result(n)
        integer :: n

        n = int(c_set_count())
    end function cosmology_set_count

    !> The key of set number index (1 to cosmology_set_count). An empty text and a status when index is out of range.
    function cosmology_set_key(index, status) result(text)
        integer, intent(in) :: index
        integer, intent(out), optional :: status
        character(len=:), allocatable :: text
        character(kind=c_char) :: buffer(128)
        integer(c_int32_t) :: code
        integer :: i

        text = ""
        buffer = c_null_char
        code = c_set_key(int(index - 1, c_size_t), buffer, int(size(buffer), c_size_t))
        if (present(status)) status = int(code)
        if (code /= 0) return
        do i = 1, size(buffer)
            if (buffer(i) == c_null_char) exit
            text = text // buffer(i)
        end do
    end function cosmology_set_key

    !> The values of the set with the given key.
    function cosmology_set_values(key, status, detail) result(out)
        character(len=*), intent(in) :: key
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        type(cosmo_set_values) :: out
        integer(c_int32_t) :: code
        real(c_double) :: nan

        nan = ieee_value(nan, ieee_quiet_nan)
        out = cosmo_set_values(cosmo_set_number(nan, nan, nan), cosmo_set_number(nan, nan, nan), &
                cosmo_set_number(nan, nan, nan), cosmo_set_number(nan, nan, nan), &
                cosmo_set_number(nan, nan, nan), cosmo_set_number(nan, nan, nan), &
                cosmo_set_number(nan, nan, nan), nan, nan, nan, nan)
        code = c_set_values_of(trim(key) // c_null_char, out, detail)
        if (present(status)) status = int(code)
    end function cosmology_set_values

    !> The model parameters of the set with the given key. Radiation is used when use_radiation is true and the set gives it.
    function cosmology_set_params(key, use_radiation, status, detail) result(out)
        character(len=*), intent(in) :: key
        logical, intent(in) :: use_radiation
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        type(cosmo_params) :: out
        integer(c_int32_t) :: code, flag

        flag = 0
        if (use_radiation) flag = 1
        code = c_set_params(trim(key) // c_null_char, flag, out, detail)
        if (present(status)) status = int(code)
    end function cosmology_set_params

    function proper_kpc_per_arcsec_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_proper_kpc_per_arcsec(params, z, out, detail)
        if (present(status)) status = int(code)
    end function proper_kpc_per_arcsec_f64

    function proper_kpc_per_arcsec_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_proper_kpc_per_arcsec_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function proper_kpc_per_arcsec_f32

    function lookback_time_between_f64(params, z1, z2, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z1
        real(c_double), intent(in) :: z2
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_lookback_time_between(params, z1, z2, out, detail)
        if (present(status)) status = int(code)
    end function lookback_time_between_f64

    function lookback_time_between_f32(params, z1, z2, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z1
        real(c_float), intent(in) :: z2
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_lookback_time_between_f32(params, z1, z2, out, detail)
        if (present(status)) status = int(code)
    end function lookback_time_between_f32

    function survey_comoving_volume_f64(params, z1, z2, area_deg2, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z1
        real(c_double), intent(in) :: z2
        real(c_double), intent(in) :: area_deg2
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_survey_comoving_volume(params, z1, z2, area_deg2, out, detail)
        if (present(status)) status = int(code)
    end function survey_comoving_volume_f64

    function survey_comoving_volume_f32(params, z1, z2, area_deg2, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z1
        real(c_float), intent(in) :: z2
        real(c_float), intent(in) :: area_deg2
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_survey_comoving_volume_f32(params, z1, z2, area_deg2, out, detail)
        if (present(status)) status = int(code)
    end function survey_comoving_volume_f32

    function virial_overdensity_bn98_f64(params, z, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_virial_overdensity_bn98(params, z, out, detail)
        if (present(status)) status = int(code)
    end function virial_overdensity_bn98_f64

    function virial_overdensity_bn98_f32(params, z, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_virial_overdensity_bn98_f32(params, z, out, detail)
        if (present(status)) status = int(code)
    end function virial_overdensity_bn98_f32

    function halo_radius_kpc_f64(params, z, mass_msun, overdensity, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        real(c_double), intent(in) :: mass_msun
        real(c_double), intent(in) :: overdensity
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_halo_radius_kpc(params, z, mass_msun, overdensity, out, detail)
        if (present(status)) status = int(code)
    end function halo_radius_kpc_f64

    function halo_radius_kpc_f32(params, z, mass_msun, overdensity, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        real(c_float), intent(in) :: mass_msun
        real(c_float), intent(in) :: overdensity
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_halo_radius_kpc_f32(params, z, mass_msun, overdensity, out, detail)
        if (present(status)) status = int(code)
    end function halo_radius_kpc_f32

    function halo_mass_msun_f64(params, z, radius_kpc, overdensity, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        real(c_double), intent(in) :: radius_kpc
        real(c_double), intent(in) :: overdensity
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_halo_mass_msun(params, z, radius_kpc, overdensity, out, detail)
        if (present(status)) status = int(code)
    end function halo_mass_msun_f64

    function halo_mass_msun_f32(params, z, radius_kpc, overdensity, status, detail) result(out)
        type(cosmo_params_f32), intent(in) :: params
        real(c_float), intent(in) :: z
        real(c_float), intent(in) :: radius_kpc
        real(c_float), intent(in) :: overdensity
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_halo_mass_msun_f32(params, z, radius_kpc, overdensity, out, detail)
        if (present(status)) status = int(code)
    end function halo_mass_msun_f32

    function luminosity_erg_s_f64(params, z, flux_erg_s_cm2, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        real(c_double), intent(in) :: flux_erg_s_cm2
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_luminosity_erg_s(params, z, flux_erg_s_cm2, out, detail)
        if (present(status)) status = int(code)
    end function luminosity_erg_s_f64

    function flux_erg_s_cm2_f64(params, z, luminosity_erg_s, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        real(c_double), intent(in) :: luminosity_erg_s
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_flux_erg_s_cm2(params, z, luminosity_erg_s, out, detail)
        if (present(status)) status = int(code)
    end function flux_erg_s_cm2_f64

    function band_luminosity_erg_s_f64(params, z, flux_erg_s_cm2, photon_index, status, detail) result(out)
        type(cosmo_params), intent(in) :: params
        real(c_double), intent(in) :: z
        real(c_double), intent(in) :: flux_erg_s_cm2
        real(c_double), intent(in) :: photon_index
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_band_luminosity_erg_s(params, z, flux_erg_s_cm2, photon_index, out, detail)
        if (present(status)) status = int(code)
    end function band_luminosity_erg_s_f64

    function nfw_density_msun_kpc3_f64(mass_msun, radius_kpc, concentration, r_kpc, status, detail) result(out)
        real(c_double), intent(in) :: mass_msun
        real(c_double), intent(in) :: radius_kpc
        real(c_double), intent(in) :: concentration
        real(c_double), intent(in) :: r_kpc
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_nfw_density_msun_kpc3(mass_msun, radius_kpc, concentration, r_kpc, out, detail)
        if (present(status)) status = int(code)
    end function nfw_density_msun_kpc3_f64

    function nfw_density_msun_kpc3_f32(mass_msun, radius_kpc, concentration, r_kpc, status, detail) result(out)
        real(c_float), intent(in) :: mass_msun
        real(c_float), intent(in) :: radius_kpc
        real(c_float), intent(in) :: concentration
        real(c_float), intent(in) :: r_kpc
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_nfw_density_msun_kpc3_f32(mass_msun, radius_kpc, concentration, r_kpc, out, detail)
        if (present(status)) status = int(code)
    end function nfw_density_msun_kpc3_f32

    function nfw_enclosed_mass_msun_f64(mass_msun, radius_kpc, concentration, r_kpc, status, detail) result(out)
        real(c_double), intent(in) :: mass_msun
        real(c_double), intent(in) :: radius_kpc
        real(c_double), intent(in) :: concentration
        real(c_double), intent(in) :: r_kpc
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_nfw_enclosed_mass_msun(mass_msun, radius_kpc, concentration, r_kpc, out, detail)
        if (present(status)) status = int(code)
    end function nfw_enclosed_mass_msun_f64

    function nfw_enclosed_mass_msun_f32(mass_msun, radius_kpc, concentration, r_kpc, status, detail) result(out)
        real(c_float), intent(in) :: mass_msun
        real(c_float), intent(in) :: radius_kpc
        real(c_float), intent(in) :: concentration
        real(c_float), intent(in) :: r_kpc
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_nfw_enclosed_mass_msun_f32(mass_msun, radius_kpc, concentration, r_kpc, out, detail)
        if (present(status)) status = int(code)
    end function nfw_enclosed_mass_msun_f32

    function nfw_circular_velocity_km_s_f64(mass_msun, radius_kpc, concentration, r_kpc, status, detail) result(out)
        real(c_double), intent(in) :: mass_msun
        real(c_double), intent(in) :: radius_kpc
        real(c_double), intent(in) :: concentration
        real(c_double), intent(in) :: r_kpc
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_nfw_circular_velocity_km_s(mass_msun, radius_kpc, concentration, r_kpc, out, detail)
        if (present(status)) status = int(code)
    end function nfw_circular_velocity_km_s_f64

    function nfw_circular_velocity_km_s_f32(mass_msun, radius_kpc, concentration, r_kpc, status, detail) result(out)
        real(c_float), intent(in) :: mass_msun
        real(c_float), intent(in) :: radius_kpc
        real(c_float), intent(in) :: concentration
        real(c_float), intent(in) :: r_kpc
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_nfw_circular_velocity_km_s_f32(mass_msun, radius_kpc, concentration, r_kpc, out, detail)
        if (present(status)) status = int(code)
    end function nfw_circular_velocity_km_s_f32

    function nfw_potential_km2_s2_f64(mass_msun, radius_kpc, concentration, r_kpc, status, detail) result(out)
        real(c_double), intent(in) :: mass_msun
        real(c_double), intent(in) :: radius_kpc
        real(c_double), intent(in) :: concentration
        real(c_double), intent(in) :: r_kpc
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_nfw_potential_km2_s2(mass_msun, radius_kpc, concentration, r_kpc, out, detail)
        if (present(status)) status = int(code)
    end function nfw_potential_km2_s2_f64

    function nfw_potential_km2_s2_f32(mass_msun, radius_kpc, concentration, r_kpc, status, detail) result(out)
        real(c_float), intent(in) :: mass_msun
        real(c_float), intent(in) :: radius_kpc
        real(c_float), intent(in) :: concentration
        real(c_float), intent(in) :: r_kpc
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_nfw_potential_km2_s2_f32(mass_msun, radius_kpc, concentration, r_kpc, out, detail)
        if (present(status)) status = int(code)
    end function nfw_potential_km2_s2_f32

    function nfw_convert_concentration_f64(concentration, overdensity_from, overdensity_to, status, detail) result(out)
        real(c_double), intent(in) :: concentration
        real(c_double), intent(in) :: overdensity_from
        real(c_double), intent(in) :: overdensity_to
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_nfw_convert_concentration(concentration, overdensity_from, overdensity_to, out, detail)
        if (present(status)) status = int(code)
    end function nfw_convert_concentration_f64

    function nfw_convert_concentration_f32(concentration, overdensity_from, overdensity_to, status, detail) result(out)
        real(c_float), intent(in) :: concentration
        real(c_float), intent(in) :: overdensity_from
        real(c_float), intent(in) :: overdensity_to
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_nfw_convert_concentration_f32(concentration, overdensity_from, overdensity_to, out, detail)
        if (present(status)) status = int(code)
    end function nfw_convert_concentration_f32

    function halo_concentration_f64(key, mass_msun_per_h, z, status, detail) result(out)
        character(len=*), intent(in) :: key
        real(c_double), intent(in) :: mass_msun_per_h
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_halo_concentration(trim(key) // c_null_char, mass_msun_per_h, z, out, detail)
        if (present(status)) status = int(code)
    end function halo_concentration_f64

    function halo_concentration_f32(key, mass_msun_per_h, z, status, detail) result(out)
        character(len=*), intent(in) :: key
        real(c_float), intent(in) :: mass_msun_per_h
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_halo_concentration_f32(trim(key) // c_null_char, mass_msun_per_h, z, out, detail)
        if (present(status)) status = int(code)
    end function halo_concentration_f32

    function halo_multiplicity_f64(key, sigma, z, status, detail) result(out)
        character(len=*), intent(in) :: key
        real(c_double), intent(in) :: sigma
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_halo_multiplicity(trim(key) // c_null_char, sigma, z, out, detail)
        if (present(status)) status = int(code)
    end function halo_multiplicity_f64

    function halo_multiplicity_f32(key, sigma, z, status, detail) result(out)
        character(len=*), intent(in) :: key
        real(c_float), intent(in) :: sigma
        real(c_float), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_float) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_halo_multiplicity_f32(trim(key) // c_null_char, sigma, z, out, detail)
        if (present(status)) status = int(code)
    end function halo_multiplicity_f32

end module ricemath_cosmo_halo
