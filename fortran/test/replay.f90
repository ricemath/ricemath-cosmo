!> Replays the results of the native library and compares all bits.
!> RICEMATH_COSMO_RESULTS names the result file that tools/gate.sh makes.
program replay
    use, intrinsic :: iso_fortran_env, only: int64, real64
    use, intrinsic :: iso_c_binding, only: c_double, c_float
    use, intrinsic :: ieee_arithmetic, only: ieee_is_nan
    use ricemath_cosmo
    implicit none

    type(cosmo_params) :: p
    type(cosmo_params_f32) :: q
    type(cosmo_error_detail) :: detail
    real(c_double) :: r8(8), x(2), args(11)
    real(c_float) :: r4(8), y(2)
    integer :: code, count_out, unit, io, rows, failed, nargs, status, i
    character(len=1024) :: path, line, part(8), item(11)

    call get_environment_variable("RICEMATH_COSMO_RESULTS", path, status=io)
    if (io /= 0) error stop "replay: set RICEMATH_COSMO_RESULTS to the result file"
    open (newunit=unit, file=trim(path), status="old", action="read")
    rows = 0
    failed = 0
    do
        read (unit, "(a)", iostat=io) line
        if (io /= 0) exit
        if (line(1:1) /= "R") cycle
        rows = rows + 1
        call split(line, achar(9), part, i)
        if (i /= 8) error stop "replay: bad line"
        call split(part(5), ",", item, nargs)
        args = 0
        do i = 1, nargs
            args(i) = from_hex(item(i))
        end do
        read (part(6), *) status
        x = args(10:11)
        y = real(x, c_float)
        if (part(2) == "f64") then
            p = cosmo_params(args(3), args(4), args(5), args(6), args(7), args(8), args(9), &
                    nint(args(1)), nint(args(2)))
            call run_r8(trim(part(3)))
        else
            q = cosmo_params_f32(real(args(3), c_float), real(args(4), c_float), &
                    real(args(5), c_float), real(args(6), c_float), real(args(7), c_float), &
                    real(args(8), c_float), real(args(9), c_float), nint(args(1)), nint(args(2)))
            call run_r4(trim(part(3)))
            r8 = real(r4, c_double)
        end if
        call compare()
    end do
    close (unit)
    print "(a, i0, a, i0, a)", "replay: ", rows, " rows, ", failed, " failed"
    if (failed /= 0 .or. rows < 17000) error stop 1

contains

    subroutine compare()
        integer :: n, k
        logical :: same

        same = cosmo_error_kind(code) == status
        if (same .and. status == 0) then
            call split(part(7), ",", item, n)
            same = n == count_out
            do k = 1, min(n, count_out)
                same = same .and. transfer(r8(k), 0_int64) == transfer(from_hex(item(k)), 0_int64)
            end do
        else if (same) then
            same = ieee_is_nan(r8(1)) .and. detail%code == code
            if (part(8) /= "-") same = same .and. cosmo_detail_field(detail) == trim(part(8))
        end if
        if (.not. same) then
            failed = failed + 1
            if (failed <= 10) print "(a)", trim(part(2)) // " " // trim(part(3)) // " " // trim(part(4))
        end if
    end subroutine compare

    function from_hex(text) result(value)
        character(len=*), intent(in) :: text
        real(real64) :: value
        integer(int64) :: bits
        integer :: k, digit

        bits = 0
        do k = 1, 16
            digit = index("0123456789abcdef", text(k:k)) - 1
            if (digit < 0) error stop "replay: bad hex number"
            bits = ior(ishft(bits, 4), int(digit, int64))
        end do
        value = transfer(bits, value)
    end function from_hex

    subroutine split(text, mark, items, n)
        character(len=*), intent(in) :: text
        character, intent(in) :: mark
        character(len=*), intent(out) :: items(:)
        integer, intent(out) :: n
        integer :: first, k

        items = ""
        n = 0
        first = 1
        do k = 1, len_trim(text) + 1
            if (k <= len_trim(text)) then
                if (text(k:k) /= mark) cycle
            end if
            n = n + 1
            if (n <= size(items)) items(n) = text(first:k - 1)
            first = k + 1
        end do
    end subroutine split

    subroutine run_r4(name)
        character(len=*), intent(in) :: name

        select case (name)
        case ("model")
            block
                type(cosmo_model_values_f32) :: m
                m = model_values(q, code, detail)
                r4(1:7) = [m%h0, m%om0, m%ode0, m%ogamma0, m%onu0, m%or0, m%ok0]
                r4(8) = real(m%flat, kind(r4))
                count_out = 8
            end block
            return
        case ("e_function")
        r4(1) = e_function(q, y(1), code, detail)
        case ("inv_e_function")
        r4(1) = inv_e_function(q, y(1), code, detail)
        case ("hubble_parameter")
        r4(1) = hubble_parameter(q, y(1), code, detail)
        case ("comoving_distance")
        r4(1) = comoving_distance(q, y(1), code, detail)
        case ("luminosity_distance")
        r4(1) = luminosity_distance(q, y(1), code, detail)
        case ("angular_diameter_distance")
        r4(1) = angular_diameter_distance(q, y(1), code, detail)
        case ("omega_matter")
        r4(1) = omega_matter(q, y(1), code, detail)
        case ("omega_dark_energy")
        r4(1) = omega_dark_energy(q, y(1), code, detail)
        case ("omega_photon")
        r4(1) = omega_photon(q, y(1), code, detail)
        case ("omega_neutrino")
        r4(1) = omega_neutrino(q, y(1), code, detail)
        case ("omega_curvature")
        r4(1) = omega_curvature(q, y(1), code, detail)
        case ("dark_energy_density_scale")
        r4(1) = dark_energy_density_scale(q, y(1), code, detail)
        case ("dark_energy_w")
        r4(1) = dark_energy_w(q, y(1), code, detail)
        case ("critical_density")
        r4(1) = critical_density(q, y(1), code, detail)
        case ("lookback_time")
        r4(1) = lookback_time(q, y(1), code, detail)
        case ("age")
        r4(1) = age(q, y(1), code, detail)
        case ("transverse_comoving_distance")
        r4(1) = transverse_comoving_distance(q, y(1), code, detail)
        case ("comoving_volume")
        r4(1) = comoving_volume(q, y(1), code, detail)
        case ("differential_comoving_volume")
        r4(1) = differential_comoving_volume(q, y(1), code, detail)
        case ("distance_modulus")
        r4(1) = distance_modulus(q, y(1), code, detail)
        case ("proper_kpc_per_arcmin")
        r4(1) = proper_kpc_per_arcmin(q, y(1), code, detail)
        case ("comoving_kpc_per_arcmin")
        r4(1) = comoving_kpc_per_arcmin(q, y(1), code, detail)
        case ("growth_factor")
        r4(1) = growth_factor(q, y(1), code, detail)
        case ("growth_rate")
        r4(1) = growth_rate(q, y(1), code, detail)
        case ("particle_horizon")
        r4(1) = particle_horizon(q, y(1), code, detail)
        case ("redshift_at_comoving_distance")
        r4(1) = redshift_at_comoving_distance(q, y(1), code, detail)
        case ("redshift_at_luminosity_distance")
        r4(1) = redshift_at_luminosity_distance(q, y(1), code, detail)
        case ("redshift_at_distance_modulus")
        r4(1) = redshift_at_distance_modulus(q, y(1), code, detail)
        case ("redshift_at_lookback_time")
        r4(1) = redshift_at_lookback_time(q, y(1), code, detail)
        case ("redshift_at_age")
        r4(1) = redshift_at_age(q, y(1), code, detail)
        case ("hubble_time")
        r4(1) = hubble_time(q, code, detail)
        case ("hubble_distance")
        r4(1) = hubble_distance(q, code, detail)
        case ("comoving_distance_between")
        r4(1) = comoving_distance_between(q, y(1), y(2), code, detail)
        case ("angular_diameter_distance_between")
        r4(1) = angular_diameter_distance_between(q, y(1), y(2), code, detail)
        case ("comoving_volume_between")
        r4(1) = comoving_volume_between(q, y(1), y(2), code, detail)
        case ("sound_horizon")
        r4(1) = sound_horizon(q, y(1), y(2), code, detail)
        case default
            error stop "replay: unknown function"
        end select
        count_out = 1
    end subroutine run_r4

    subroutine run_r8(name)
        character(len=*), intent(in) :: name

        select case (name)
        case ("model")
            block
                type(cosmo_model_values) :: m
                m = model_values(p, code, detail)
                r8(1:7) = [m%h0, m%om0, m%ode0, m%ogamma0, m%onu0, m%or0, m%ok0]
                r8(8) = real(m%flat, kind(r8))
                count_out = 8
            end block
            return
        case ("e_function")
        r8(1) = e_function(p, x(1), code, detail)
        case ("inv_e_function")
        r8(1) = inv_e_function(p, x(1), code, detail)
        case ("hubble_parameter")
        r8(1) = hubble_parameter(p, x(1), code, detail)
        case ("comoving_distance")
        r8(1) = comoving_distance(p, x(1), code, detail)
        case ("luminosity_distance")
        r8(1) = luminosity_distance(p, x(1), code, detail)
        case ("angular_diameter_distance")
        r8(1) = angular_diameter_distance(p, x(1), code, detail)
        case ("omega_matter")
        r8(1) = omega_matter(p, x(1), code, detail)
        case ("omega_dark_energy")
        r8(1) = omega_dark_energy(p, x(1), code, detail)
        case ("omega_photon")
        r8(1) = omega_photon(p, x(1), code, detail)
        case ("omega_neutrino")
        r8(1) = omega_neutrino(p, x(1), code, detail)
        case ("omega_curvature")
        r8(1) = omega_curvature(p, x(1), code, detail)
        case ("dark_energy_density_scale")
        r8(1) = dark_energy_density_scale(p, x(1), code, detail)
        case ("dark_energy_w")
        r8(1) = dark_energy_w(p, x(1), code, detail)
        case ("critical_density")
        r8(1) = critical_density(p, x(1), code, detail)
        case ("lookback_time")
        r8(1) = lookback_time(p, x(1), code, detail)
        case ("age")
        r8(1) = age(p, x(1), code, detail)
        case ("transverse_comoving_distance")
        r8(1) = transverse_comoving_distance(p, x(1), code, detail)
        case ("comoving_volume")
        r8(1) = comoving_volume(p, x(1), code, detail)
        case ("differential_comoving_volume")
        r8(1) = differential_comoving_volume(p, x(1), code, detail)
        case ("distance_modulus")
        r8(1) = distance_modulus(p, x(1), code, detail)
        case ("proper_kpc_per_arcmin")
        r8(1) = proper_kpc_per_arcmin(p, x(1), code, detail)
        case ("comoving_kpc_per_arcmin")
        r8(1) = comoving_kpc_per_arcmin(p, x(1), code, detail)
        case ("growth_factor")
        r8(1) = growth_factor(p, x(1), code, detail)
        case ("growth_rate")
        r8(1) = growth_rate(p, x(1), code, detail)
        case ("particle_horizon")
        r8(1) = particle_horizon(p, x(1), code, detail)
        case ("redshift_at_comoving_distance")
        r8(1) = redshift_at_comoving_distance(p, x(1), code, detail)
        case ("redshift_at_luminosity_distance")
        r8(1) = redshift_at_luminosity_distance(p, x(1), code, detail)
        case ("redshift_at_distance_modulus")
        r8(1) = redshift_at_distance_modulus(p, x(1), code, detail)
        case ("redshift_at_lookback_time")
        r8(1) = redshift_at_lookback_time(p, x(1), code, detail)
        case ("redshift_at_age")
        r8(1) = redshift_at_age(p, x(1), code, detail)
        case ("hubble_time")
        r8(1) = hubble_time(p, code, detail)
        case ("hubble_distance")
        r8(1) = hubble_distance(p, code, detail)
        case ("comoving_distance_between")
        r8(1) = comoving_distance_between(p, x(1), x(2), code, detail)
        case ("angular_diameter_distance_between")
        r8(1) = angular_diameter_distance_between(p, x(1), x(2), code, detail)
        case ("comoving_volume_between")
        r8(1) = comoving_volume_between(p, x(1), x(2), code, detail)
        case ("sound_horizon")
        r8(1) = sound_horizon(p, x(1), x(2), code, detail)
        case default
            error stop "replay: unknown function"
        end select
        count_out = 1
    end subroutine run_r8

end program replay
