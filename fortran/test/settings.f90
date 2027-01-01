!> Settings: the functions that use the default settings give the bits of the plain functions that use the
!> model parameters of the settings (the plain functions are replayed against tests/data by replay and halo).
!> The keys, the config text, the fingerprint and the errors are checked here.
program settings
    use, intrinsic :: iso_c_binding, only: c_double, c_int64_t
    use, intrinsic :: ieee_arithmetic, only: ieee_is_nan
    use ricemath_cosmo
    use ricemath_cosmo_halo
    use ricemath_cosmo_settings
    implicit none

    type(cosmo_settings) :: s, t
    type(cosmo_params) :: p
    type(cosmo_error_detail) :: detail
    type(cosmo_key_info) :: info
    real(c_double) :: d, e, z
    integer(c_int64_t) :: f1, f2
    integer :: status, applied, i
    character(len=:), allocatable :: text

    s = settings_default(status)
    call check(status == COSMO_OK, "default")
    call settings_validate(s, status)
    call check(status == COSMO_OK, "validate")
    p = settings_cosmology(s, status)
    call check(status == COSMO_OK, "cosmology")
    d = settings_get(s, "parameters.h0", status)
    call check(status == COSMO_OK .and. same(p%h0, d), "get h0")

    z = 0.7_c_double
    d = settings_comoving_distance(s, z, status)
    call check(status == COSMO_OK .and. same(d, comoving_distance(p, z)), "comoving_distance")
    d = settings_luminosity_distance(s, z, status)
    call check(status == COSMO_OK .and. same(d, luminosity_distance(p, z)), "luminosity_distance")
    d = settings_angular_diameter_distance(s, z, status)
    call check(status == COSMO_OK .and. same(d, angular_diameter_distance(p, z)), "angular_diameter_distance")
    d = settings_distance_modulus(s, z, status)
    call check(status == COSMO_OK .and. same(d, distance_modulus(p, z)), "distance_modulus")
    d = settings_lookback_time(s, z, status)
    call check(status == COSMO_OK .and. same(d, lookback_time(p, z)), "lookback_time")
    d = settings_age(s, z, status)
    call check(status == COSMO_OK .and. same(d, age(p, z)), "age")
    d = settings_proper_kpc_per_arcsec(s, z, status)
    call check(status == COSMO_OK .and. same(d, proper_kpc_per_arcsec(p, z)), "proper_kpc_per_arcsec")
    d = settings_luminosity_erg_s(s, z, 1.0e-12_c_double, status)
    call check(status == COSMO_OK .and. same(d, luminosity_erg_s(p, z, 1.0e-12_c_double)), "luminosity_erg_s")
    d = settings_halo_radius_kpc(s, 0.3_c_double, 1.0e13_c_double, status)
    call check(status == COSMO_OK .and. d > 0.0_c_double, "halo_radius_kpc")
    e = settings_halo_mass_msun(s, 0.3_c_double, d, status)
    call check(status == COSMO_OK .and. abs(e - 1.0e13_c_double) <= 1.0e-6_c_double * 1.0e13_c_double, "halo_mass_msun")
    d = settings_halo_concentration(s, 1.0e13_c_double, 0.3_c_double, status)
    call check(status == COSMO_OK .and. d > 0.0_c_double, "halo_concentration")
    d = settings_halo_multiplicity(s, 1.0_c_double, 0.3_c_double, status)
    call check(status == COSMO_OK .and. d > 0.0_c_double, "halo_multiplicity")

    ! set, set_with_sd, set_named, yaml
    t = settings_default()
    call settings_set(t, "parameters.h0", 67.0_c_double, status)
    call check(status == COSMO_OK .and. same(settings_get(t, "parameters.h0"), 67.0_c_double), "set")
    call settings_set_with_sd(t, "parameters.h0", 68.0_c_double, 0.5_c_double, status)
    call check(status == COSMO_OK .and. same(settings_get(t, "parameters.h0_sd"), 0.5_c_double), "set_with_sd")
    call settings_set_named(t, "parameters", "planck2018_ttteee_lowe_lensing_bao", status)
    call check(status == COSMO_OK, "set_named")
    f1 = settings_fingerprint(s, status)
    call check(status == COSMO_OK, "fingerprint")
    f2 = settings_fingerprint(t, status)
    call check(status == COSMO_OK .and. f1 /= f2, "fingerprint differs")
    text = settings_yaml(t, status)
    call check(status == COSMO_OK .and. len(text) > 0, "yaml")
    s = settings_default()
    call settings_apply_yaml(s, text, applied, status)
    call check(status == COSMO_OK .and. applied > 0, "apply_yaml")
    call check(settings_fingerprint(s) == f2, "yaml round trip")
    call settings_apply_yaml(s, "cosmo:" // achar(10) // "  no_such_key: 1" // achar(10), applied, status, detail)
    call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. settings_fingerprint(s) == f2, "apply_yaml error")

    ! info
    call check(settings_info_count() > 0, "info_count")
    do i = 1, settings_info_count()
        info = settings_info(i, status)
        call check(status == COSMO_OK .and. info%key(1) /= achar(0), "info")
    end do
    info = settings_info(settings_info_count() + 1, status)
    call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT, "info index")

    ! one invalid input for each function that takes one
    d = settings_get(s, "no_such_key", status)
    call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "get key")
    call settings_set(s, "no_such_key", 1.0_c_double, status)
    call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT, "set key")
    d = settings_comoving_distance(s, -2.0_c_double, status)
    call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "comoving_distance z")
    d = settings_halo_radius_kpc(s, 0.0_c_double, -1.0_c_double, status)
    call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "halo_radius_kpc mass")
    print "(a)", "settings: all checks passed"

contains

    function same(a, b) result(ok)
        real(c_double), intent(in) :: a, b
        logical :: ok

        ok = transfer(a, 0_c_int64_t) == transfer(b, 0_c_int64_t)
    end function same

    subroutine check(ok, what)
        logical, intent(in) :: ok
        character(len=*), intent(in) :: what

        if (ok) return
        print "(a)", "settings: failed: " // what
        error stop 1
    end subroutine check

end program settings
