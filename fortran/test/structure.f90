!> Compares the transfer, power spectrum, sigma8 and redshift functions with the reference files
!> of tests/data/ (read in place) at the bound of the Rust tests, and checks rejected input.
!> RICEMATH_COSMO_DATA names the folder tests/data.
program structure
    use, intrinsic :: iso_c_binding, only: c_double, c_float
    use, intrinsic :: ieee_arithmetic, only: ieee_is_nan
    use ricemath_cosmo
    implicit none

    real(c_double), parameter :: amplitude = 2.5e4_c_double
    character(len=1024) :: dir
    integer :: failed, rows, io, status

    failed = 0
    rows = 0
    call get_environment_variable("RICEMATH_COSMO_DATA", dir, status=io)
    if (io /= 0) error stop "structure: set RICEMATH_COSMO_DATA to tests/data"
    call replay_transfer()
    call replay_power()
    call replay_redshift()
    call rejects()
    print "(a, i0, a, i0, a)", "structure: ", rows, " rows, ", failed, " failed"
    if (failed /= 0 .or. rows < 160) error stop 1

contains

    subroutine check(ok, text)
        logical, intent(in) :: ok
        character(len=*), intent(in) :: text
        if (.not. ok) then
            failed = failed + 1
            print "(a)", "FAILED: " // text
        end if
    end subroutine check

    subroutine split(text, items, n)
        character(len=*), intent(in) :: text
        character(len=*), intent(out) :: items(:)
        integer, intent(out) :: n
        integer :: first, k

        items = ""
        n = 0
        first = 1
        do k = 1, len_trim(text) + 1
            if (k <= len_trim(text)) then
                if (text(k:k) /= achar(9)) cycle
            end if
            n = n + 1
            if (n <= size(items)) items(n) = text(first:k - 1)
            first = k + 1
        end do
    end subroutine split

    function num(text) result(value)
        character(len=*), intent(in) :: text
        real(c_double) :: value
        read (text, *) value
    end function num

    function near(got, want, rel, extra) result(ok)
        real(c_double), intent(in) :: got, want, rel, extra
        logical :: ok
        ok = abs(got - want) <= rel * (abs(want) + extra)
    end function near

    subroutine replay_transfer()
        character(len=1024) :: line, f(12)
        integer :: unit, n, j
        real(c_double) :: a(8), o, rel, g8, g4
        real(c_float) :: s

        open (newunit=unit, file=trim(dir) // "/transfer_eh98.tsv", status="old", action="read")
        do
            read (unit, "(a)", iostat=io) line
            if (io /= 0) exit
            if (line(1:1) == "#" .or. line(1:8) == "function") cycle
            call split(line, f, n)
            a(1:5) = [(num(f(j)), j = 2, 6)]
            o = num(f(7))
            rel = num(f(8))
            if (trim(f(1)) == "transfer_eh98") then
                g8 = transfer_eh98(a(5), a(1), a(2), a(3), a(4), status)
                s = transfer_eh98(real(a(5), c_float), real(a(1), c_float), real(a(2), c_float), &
                        real(a(3), c_float), real(a(4), c_float))
            else
                g8 = transfer_eh98_nowiggle(a(5), a(1), a(2), a(3), a(4), status)
                s = transfer_eh98_nowiggle(real(a(5), c_float), real(a(1), c_float), &
                        real(a(2), c_float), real(a(3), c_float), real(a(4), c_float))
            end if
            g4 = real(s, c_double)
            rows = rows + 1
            call check(status == 0 .and. near(g8, o, rel, 1.0e-3_c_double), trim(f(1)) // " f64")
            call check(near(g4, o, rel * 1.0e9_c_double, 1.0e-3_c_double), trim(f(1)) // " f32")
        end do
        close (unit)
    end subroutine replay_transfer

    subroutine replay_power()
        character(len=1024) :: line, f(12)
        integer :: unit, n, j
        real(c_double) :: a(5), o, rel, g8, a1, a2
        real(c_float) :: s
        type(cosmo_params) :: p
        type(cosmo_params_f32) :: q

        open (newunit=unit, file=trim(dir) // "/power_spectrum.tsv", status="old", action="read")
        do
            read (unit, "(a)", iostat=io) line
            if (io /= 0) exit
            if (line(1:1) == "#" .or. line(1:8) == "function") cycle
            call split(line, f, n)
            a(1:5) = [(num(f(j)), j = 2, 6)]
            a1 = num(f(7))
            a2 = num(f(8))
            o = num(f(9))
            rel = num(f(10))
            p = cosmo_params(h0=100.0_c_double * a(3), om0=a(1))
            q = cosmo_params_f32(h0=real(100.0_c_double * a(3), c_float), om0=real(a(1), c_float))
            select case (trim(f(1)))
            case ("power")
                g8 = power_spectrum_eh98(p, a1, a2, a(5), amplitude, a(2), a(4), status)
                s = power_spectrum_eh98(q, real(a1, c_float), real(a2, c_float), real(a(5), c_float), &
                        real(amplitude, c_float), real(a(2), c_float), real(a(4), c_float))
            case ("sigma8")
                g8 = sigma8_from_amplitude(p, a(5), a1, a(2), a(4), status)
                s = sigma8_from_amplitude(q, real(a(5), c_float), real(a1, c_float), real(a(2), c_float), &
                        real(a(4), c_float))
            case default
                g8 = amplitude_from_sigma8(p, a(5), a1, a(2), a(4), status)
                s = amplitude_from_sigma8(q, real(a(5), c_float), real(a1, c_float), real(a(2), c_float), &
                        real(a(4), c_float))
            end select
            rows = rows + 1
            call check(status == 0 .and. near(g8, o, rel, 0.0_c_double), trim(f(1)) // " f64")
            call check(near(real(s, c_double), o, rel * 1.0e5_c_double, 0.0_c_double), trim(f(1)) // " f32")
        end do
        close (unit)
    end subroutine replay_power

    subroutine replay_redshift()
        character(len=1024) :: line, f(12)
        integer :: unit, n
        real(c_double) :: o, k, g8
        real(c_float) :: s

        open (newunit=unit, file=trim(dir) // "/recombination.tsv", status="old", action="read")
        do
            read (unit, "(a)", iostat=io) line
            if (io /= 0) exit
            if (line(1:1) == "#" .or. line(1:8) == "function") cycle
            call split(line, f, n)
            if (trim(f(2)) /= "f64") cycle
            o = num(f(5))
            k = num(f(7))
            if (trim(f(1)) == "recombination_redshift_hs96") then
                g8 = recombination_redshift_hs96(num(f(3)), num(f(4)), status)
                s = recombination_redshift_hs96(real(num(f(3)), c_float), real(num(f(4)), c_float))
            else
                g8 = drag_redshift_eh98(num(f(3)), num(f(4)), status)
                s = drag_redshift_eh98(real(num(f(3)), c_float), real(num(f(4)), c_float))
            end if
            rows = rows + 1
            call check(status == 0 .and. near(g8, o, k * epsilon(1.0_c_double), 0.0_c_double), trim(f(1)) // " f64")
            call check(near(real(s, c_double), o, 1.0e-3_c_double, 0.0_c_double), trim(f(1)) // " f32")
        end do
        close (unit)
    end subroutine replay_redshift

    subroutine rejects()
        type(cosmo_params) :: p
        type(cosmo_error_detail) :: detail
        real(c_double) :: d

        p = cosmo_params(h0=70.0_c_double, om0=0.3_c_double)
        d = transfer_eh98(0.1_c_double, 0.3_c_double, 0.0_c_double, 0.7_c_double, 2.725_c_double, status, detail)
        call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "transfer_eh98 omega_b 0")
        call check(cosmo_detail_field(detail) == "omega_b", "transfer_eh98 field")
        d = transfer_eh98_nowiggle(-1.0_c_double, 0.3_c_double, 0.05_c_double, 0.7_c_double, 2.725_c_double, status)
        call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "nowiggle k < 0")
        d = power_spectrum_eh98(p, 0.1_c_double, -2.0_c_double, 0.96_c_double, amplitude, 0.05_c_double, &
                2.725_c_double, status)
        call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "power z < -1")
        d = sigma8_from_amplitude(p, 0.96_c_double, -1.0_c_double, 0.05_c_double, 2.725_c_double, status)
        call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "sigma8 amplitude < 0")
        d = amplitude_from_sigma8(p, 0.96_c_double, -1.0_c_double, 0.05_c_double, 2.725_c_double, status)
        call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "amplitude sigma8 < 0")
        d = recombination_redshift_hs96(-0.02_c_double, 0.14_c_double, status)
        call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "hs96 baryon < 0")
        d = drag_redshift_eh98(0.02_c_double, 0.0_c_double, status)
        call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(d), "drag matter 0")
    end subroutine rejects

end program structure
