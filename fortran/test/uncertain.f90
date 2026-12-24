!> Measured calls: nominal bits equal the plain call, the gradient, errors named std_dev, notes.
program uncertain
    use, intrinsic :: iso_c_binding, only: c_double
    use, intrinsic :: ieee_arithmetic, only: ieee_is_nan
    use ricemath_cosmo
    use ricemath_cosmo_uncertain
    implicit none

    type(cosmo_params) :: p
    type(cosmo_error_detail) :: detail
    type(measured_out) :: r
    real(c_double) :: plain, grad(1), corr(1, 1), g2(2)
    integer :: status

    p = cosmo_params(h0=70.0_c_double, om0=0.3_c_double)

    ! Plain call is unchanged and the nominal bits agree.
    plain = comoving_distance(p, 1.0_c_double, status)
    r = comoving_distance(p, measured(1.0_c_double, 0.01_c_double), status=status, grad=grad)
    call check(status == COSMO_OK, "measured status")
    call check(transfer(r%value, 0_8) == transfer(plain, 0_8), "nominal bits")
    print "(a,4es24.16,i0)", "dbg ", r%value, r%std_dev, grad(1), plain, r%note
    call check(r%std_dev > 0, "std_dev positive")
    call check(abs(r%std_dev - abs(grad(1)) * 0.01_c_double) < 1.0e-9_c_double * r%std_dev, "std_dev = |grad| * s")

    ! Identity correlation, supplied, gives the same result.
    corr = 1
    r = comoving_distance(p, measured(1.0_c_double, 0.01_c_double), corr=corr)
    call check(abs(r%std_dev - abs(grad(1)) * 0.01_c_double) < 1.0e-9_c_double * r%std_dev, "identity corr")

    ! Exact input gives zero deviation.
    r = comoving_distance(p, measured(1.0_c_double, 0.0_c_double))
    call check(abs(r%std_dev) < tiny(1.0_c_double),"exact input")

    ! Two inputs.
    r = comoving_distance_between(p, measured(0.5_c_double, 0.01_c_double), measured(1.5_c_double, 0.01_c_double), grad=g2)
    call check(r%std_dev > 0 .and. g2(1) < 0 .and. g2(2) > 0, "between gradients")

    ! Bad deviation is named; bad nominal keeps the core reason.
    r = comoving_distance(p, measured(1.0_c_double, -1.0_c_double), status=status, detail=detail)
    call check(status == COSMO_BAD_STD_DEV .and. cosmo_detail_field(detail) == "std_dev", "negative std_dev")
    call check(ieee_is_nan(r%value), "NaN on error")
    r = comoving_distance(p, measured(-2.0_c_double, 0.1_c_double), status=status, detail=detail)
    call check(cosmo_error_kind(status) == COSMO_INVALID_INPUT .and. cosmo_detail_field(detail) == "z", "bad nominal")

    ! A bad correlation matrix shape is rejected.
    r = comoving_distance(p, measured(1.0_c_double, 0.1_c_double), corr=reshape([1.0_c_double, 0.0_c_double, &
            0.0_c_double, 1.0_c_double], [2, 2]), status=status)
    call check(status == COSMO_BAD_CORRELATION, "bad corr shape")

    ! Range note: z close to 0 with a wide deviation leaves the range z >= 0.
    r = comoving_distance(p, measured(0.001_c_double, 0.1_c_double), status=status)
    call check(status == COSMO_OK, "near limit status")
    call check(r%note_kind == COSMO_NOTE_NEAR_LIMIT, "near_limit kind")
    call check(len(cosmo_note_text(r%note)) > 0, "note text")
    call check(cosmo_note_text(0) == "", "no note text")

    print "(a)", "uncertain: all checks passed"

contains

    subroutine check(ok, name)
        logical, intent(in) :: ok
        character(len=*), intent(in) :: name

        if (.not. ok) then
            print "(2a)", "FAIL: ", name
            error stop 1
        end if
    end subroutine check

end program uncertain
