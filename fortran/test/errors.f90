!> Rejected input gives a status and NaN, and the program continues. Also the text functions.
program errors
    use, intrinsic :: iso_c_binding, only: c_double, c_float
    use, intrinsic :: ieee_arithmetic, only: ieee_is_nan
    use ricemath_cosmo
    implicit none

    type(cosmo_params) :: p
    type(cosmo_params_f32) :: q
    type(cosmo_model_values) :: m
    type(cosmo_error_detail) :: detail
    real(c_double) :: d
    real(c_float) :: e
    integer :: status

    p = cosmo_params(h0=70.0_c_double, om0=0.3_c_double)
    d = comoving_distance(p, 1.0_c_double, status)
    call check(status == COSMO_OK .and. d > 0, "valid input")

    d = comoving_distance(p, -2.0_c_double, status, detail)
    call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT, "bad z: status")
    call check(ieee_is_nan(d), "bad z: NaN")
    call check(cosmo_detail_field(detail) == "z", "bad z: field")
    call check(len(cosmo_detail_reason(detail)) > 0, "bad z: reason")

    d = comoving_distance(p, -2.0_c_double)
    call check(ieee_is_nan(d), "bad z without status")

    q%h0 = -1
    q%om0 = 0.3_c_float
    e = age(q, 0.0_c_float, status)
    call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. ieee_is_nan(e), "bad h0, f32")

    p%h0 = 0
    m = model_values(p, status)
    call check(status /= COSMO_OK .and. ieee_is_nan(m%h0), "bad model")

    call check(cosmo_error_kind_name(status) == cosmo_status_name(COSMO_INVALID_INPUT), "names agree")
    call check(len(cosmo_status_name(COSMO_OK)) > 0, "status name")
    call check(len(cosmo_version()) > 0, "version")
    print "(a)", "errors: ok"

contains

    subroutine check(ok, what)
        logical, intent(in) :: ok
        character(len=*), intent(in) :: what

        if (ok) return
        print "(a)", "errors: failed: " // what
        error stop 1
    end subroutine check

end program errors
