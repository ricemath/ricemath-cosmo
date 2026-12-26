!> Halo functions, observer conveniences and named sets: compare with tests/data/halo.tsv (the tolerance of
!> tests/halo.rs), check identities, and give each function one invalid input.
program halo
    use, intrinsic :: iso_c_binding, only: c_double, c_float
    use, intrinsic :: ieee_arithmetic, only: ieee_is_nan
    use ricemath_cosmo
    use ricemath_cosmo_halo
    implicit none

    character(len=4096) :: path, line
    integer :: unit, io, count, status, n, i
    character(len=:), allocatable :: root
    type(cosmo_params) :: p
    type(cosmo_params_f32) :: q
    type(cosmo_set_values) :: v
    real(c_double) :: d, e, g

    call get_environment_variable("RICEMATH_COSMO_DATA", path, status=io)
    if (io /= 0) error stop "halo: RICEMATH_COSMO_DATA is not set"
    root = trim(path)
    open (newunit=unit, file=root // "/halo.tsv", status="old", action="read", iostat=io)
    if (io /= 0) error stop "halo: no halo.tsv"
    count = 0
    do
        read (unit, "(a)", iostat=io) line
        if (io /= 0) exit
        if (line(1:1) == "#" .or. line(1:9) == "function" // achar(9)) cycle
        call replay(line)
        count = count + 1
    end do
    close (unit)
    call check(count >= 135, "rows replayed")

    ! one invalid input for each function
    p = cosmo_params(h0=70.0_c_double, om0=0.3_c_double)
    q = cosmo_params_f32(h0=70.0_c_float, om0=0.3_c_float)
    d = proper_kpc_per_arcsec(p, -2.0_c_double, status)
    call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "proper_kpc_per_arcsec")
    d = lookback_time_between(p, 2.0_c_double, -2.0_c_double, status)
    call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "lookback_time_between")
    d = survey_comoving_volume(p, 0.1_c_double, 1.0_c_double, -5.0_c_double, status)
    call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "survey_comoving_volume")
    d = virial_overdensity_bn98(p, -2.0_c_double, status)
    call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "virial_overdensity_bn98")
    d = halo_radius_kpc(p, 0.0_c_double, -1.0_c_double, 200.0_c_double, status)
    call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "halo_radius_kpc")
    d = halo_mass_msun(p, 0.0_c_double, -1.0_c_double, 200.0_c_double, status)
    call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "halo_mass_msun")
    d = luminosity_erg_s(p, -1.0_c_double, 1.0e-12_c_double, status)
    call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "luminosity_erg_s")
    d = flux_erg_s_cm2(p, -1.0_c_double, 1.0e44_c_double, status)
    call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "flux_erg_s_cm2")
    d = band_luminosity_erg_s(p, -1.0_c_double, 1.0e-12_c_double, 2.0_c_double, status)
    call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "band_luminosity_erg_s")
    d = nfw_density_msun_kpc3(-1.0e12_c_double, 200.0_c_double, 10.0_c_double, 10.0_c_double, status)
    call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "nfw_density_msun_kpc3")
    d = nfw_enclosed_mass_msun(-1.0e12_c_double, 200.0_c_double, 10.0_c_double, 10.0_c_double, status)
    call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "nfw_enclosed_mass_msun")
    d = nfw_circular_velocity_km_s(-1.0e12_c_double, 200.0_c_double, 10.0_c_double, 10.0_c_double, status)
    call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "nfw_circular_velocity_km_s")
    d = nfw_potential_km2_s2(-1.0e12_c_double, 200.0_c_double, 10.0_c_double, 10.0_c_double, status)
    call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "nfw_potential_km2_s2")
    d = nfw_convert_concentration(-4.0_c_double, 200.0_c_double, 500.0_c_double, status)
    call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "nfw_convert_concentration")
    d = halo_concentration("duffy2008_200c_full_z0_2", -1.0e12_c_double, 0.5_c_double, status)
    call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "halo_concentration")
    d = halo_concentration("no_such_relation", 1.0e12_c_double, 0.5_c_double, status)
    call check(status /= COSMO_OK .and. ieee_is_nan(d), "halo_concentration key")
    d = halo_multiplicity("tinker2008_table2_delta200", -1.0_c_double, 0.5_c_double, status)
    call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "halo_multiplicity")
    d = real(halo_radius_kpc(q, 0.0_c_float, -1.0_c_float, 200.0_c_float, status), c_double)
    call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "halo_radius_kpc f32")

    ! observer identities
    d = lookback_time(p, 2.0_c_double) - lookback_time(p, 0.5_c_double)
    e = lookback_time_between(p, 0.5_c_double, 2.0_c_double, status)
    call check(status == COSMO_OK .and. abs(d - e) <= 1.0e-12_c_double * abs(d), "lookback additivity")
    g = 180.0_c_double / acos(-1.0_c_double)
    g = 4.0_c_double * acos(-1.0_c_double) * g * g
    d = survey_comoving_volume(p, 0.5_c_double, 1.0_c_double, g, status)
    e = comoving_volume_between(p, 0.5_c_double, 1.0_c_double)
    call check(status == COSMO_OK .and. abs(d - e) <= 1.0e-13_c_double * abs(e), "whole sky volume")
    e = luminosity_erg_s(p, 0.5_c_double, 1.0e-12_c_double, status)
    d = flux_erg_s_cm2(p, 0.5_c_double, e, status)
    call check(status == COSMO_OK .and. abs(d - 1.0e-12_c_double) <= 1.0e-12_c_double * 1.0e-12_c_double, &
            "flux round trip")
    d = band_luminosity_erg_s(p, 0.5_c_double, 1.0e-12_c_double, 2.0_c_double, status)
    g = luminosity_erg_s(p, 0.5_c_double, 1.0e-12_c_double)
    call check(status == COSMO_OK .and. abs(d - g) <= 1.0e-12_c_double * g, "band luminosity, index 2")
    d = proper_kpc_per_arcsec(p, 1.0_c_double, status)
    e = proper_kpc_per_arcmin(p, 1.0_c_double) / 60.0_c_double
    call check(status == COSMO_OK .and. abs(d - e) <= 1.0e-12_c_double * e, "kpc per arcsec")

    ! named sets
    n = cosmology_set_count()
    call check(n >= 4, "set count")
    do i = 1, n
        line = cosmology_set_key(i, status)
        call check(status == COSMO_OK .and. len_trim(line) > 0, "set key")
        v = cosmology_set_values(trim(line), status)
        call check(status == COSMO_OK .and. v%h0%value > 0, "set values")
        call check(abs(v%om0%value + v%ode0%value - 1.0_c_double) <= 1.0e-3_c_double, "om0 + ode0")
        p = cosmology_set_params(trim(line), .false., status)
        call check(status == COSMO_OK .and. abs(p%h0 - v%h0%value) <= 1.0e-12_c_double, "set params")
    end do
    line = cosmology_set_key(n + 1, status)
    call check(status /= COSMO_OK .and. len_trim(line) == 0, "set key out of range")
    v = cosmology_set_values("no_such_set", status)
    call check(status /= COSMO_OK .and. ieee_is_nan(v%h0%value), "set values, bad key")
    p = cosmology_set_params("no_such_set", .false., status)
    call check(status /= COSMO_OK, "set params, bad key")
    print "(a)", "halo: ok"

contains

    subroutine fields(text, items, m)
        character(len=*), intent(in) :: text
        character(len=64), intent(out) :: items(10)
        integer, intent(out) :: m
        integer :: start, k

        items = ""
        m = 0
        start = 1
        do k = 1, len_trim(text) + 1
            if (k > len_trim(text) .or. text(min(k, len(text)):min(k, len(text))) == achar(9)) then
                m = m + 1
                if (m <= 10) items(m) = text(start:k - 1)
                start = k + 1
            end if
        end do
    end subroutine fields

    function num(text) result(x)
        character(len=*), intent(in) :: text
        real(c_double) :: x
        integer :: ios

        read (text, *, iostat=ios) x
        if (ios /= 0) error stop "halo: bad number"
    end function num

    subroutine replay(text)
        character(len=*), intent(in) :: text
        character(len=64) :: f(10)
        integer :: m, code
        real(c_double) :: a(5), oracle, got, bound, eps
        real(c_float) :: s(5), got32
        type(cosmo_params) :: pp
        type(cosmo_params_f32) :: qq
        logical :: is32
        character(len=:), allocatable :: name

        call fields(text, f, m)
        if (m /= 10) error stop "halo: bad row"
        name = trim(f(1))
        if (name == "tinker_alpha") return
        is32 = trim(f(2)) == "f32"
        a = 0
        do m = 1, 5
            if (trim(f(3 + m)) /= "-") a(m) = num(f(3 + m))
        end do
        s = real(a, c_float)
        oracle = num(f(9))
        pp = cosmo_params(h0=a(1), om0=a(2))
        qq = cosmo_params_f32(h0=s(1), om0=s(2))
        code = 0
        got = 0
        got32 = 0
        select case (name)
        case ("virial_overdensity_bn98")
            if (is32) then
                got32 = virial_overdensity_bn98(qq, s(3), code)
            else
                got = virial_overdensity_bn98(pp, a(3), code)
            end if
        case ("halo_radius_kpc")
            if (is32) then
                got32 = halo_radius_kpc(qq, s(3), s(4), s(5), code)
            else
                got = halo_radius_kpc(pp, a(3), a(4), a(5), code)
            end if
        case ("halo_mass_msun")
            if (is32) then
                got32 = halo_mass_msun(qq, s(3), s(4), s(5), code)
            else
                got = halo_mass_msun(pp, a(3), a(4), a(5), code)
            end if
        case ("nfw_density_msun_kpc3")
            if (is32) then
                got32 = nfw_density_msun_kpc3(s(1), s(2), s(3), s(4), code)
            else
                got = nfw_density_msun_kpc3(a(1), a(2), a(3), a(4), code)
            end if
        case ("nfw_enclosed_mass_msun")
            if (is32) then
                got32 = nfw_enclosed_mass_msun(s(1), s(2), s(3), s(4), code)
            else
                got = nfw_enclosed_mass_msun(a(1), a(2), a(3), a(4), code)
            end if
        case ("nfw_circular_velocity_km_s")
            if (is32) then
                got32 = nfw_circular_velocity_km_s(s(1), s(2), s(3), s(4), code)
            else
                got = nfw_circular_velocity_km_s(a(1), a(2), a(3), a(4), code)
            end if
        case ("nfw_potential_km2_s2")
            if (is32) then
                got32 = nfw_potential_km2_s2(s(1), s(2), s(3), s(4), code)
            else
                got = nfw_potential_km2_s2(a(1), a(2), a(3), a(4), code)
            end if
        case ("nfw_convert_concentration")
            if (is32) then
                got32 = nfw_convert_concentration(s(1), s(2), s(3), code)
            else
                got = nfw_convert_concentration(a(1), a(2), a(3), code)
            end if
        case ("halo_concentration")
            if (is32) then
                got32 = halo_concentration(trim(f(3)), s(1), s(2), code)
            else
                got = halo_concentration(trim(f(3)), a(1), a(2), code)
            end if
        case ("halo_multiplicity")
            if (is32) then
                got32 = halo_multiplicity(trim(f(3)), s(1), s(2), code)
            else
                got = halo_multiplicity(trim(f(3)), a(1), a(2), code)
            end if
        case default
            error stop "halo: unknown function " // name
        end select
        if (code /= 0) then
            print "(a)", "halo: error status in row: " // trim(text)
            error stop 1
        end if
        if (is32) then
            got = real(got32, c_double)
            eps = real(epsilon(1.0_c_float), c_double)
        else
            eps = epsilon(1.0_c_double)
        end if
        bound = num(f(10)) * eps * abs(oracle)
        if (abs(got - oracle) > bound) then
            print "(a, 2es24.16)", "halo: " // trim(text) // " got, bound ", got, bound
            error stop 1
        end if
    end subroutine replay

    subroutine check(ok, what)
        logical, intent(in) :: ok
        character(len=*), intent(in) :: what

        if (ok) return
        print "(a)", "halo: failed: " // what
        error stop 1
    end subroutine check

end program halo
