program distances
    use, intrinsic :: iso_c_binding, only: c_double
    use ricemath_cosmo
    implicit none

    type(cosmo_params) :: p
    type(cosmo_error_detail) :: detail
    real(c_double) :: d
    integer :: status

    p = cosmo_params(h0=70.0_c_double, om0=0.3_c_double)
    print "(a, f9.3, a)", "comoving distance:   ", comoving_distance(p, 1.0_c_double), " Mpc"
    print "(a, f9.3, a)", "luminosity distance: ", luminosity_distance(p, 1.0_c_double), " Mpc"
    print "(a, f9.3, a)", "age now:             ", age(p, 0.0_c_double), " Gyr"

    d = comoving_distance(p, -2.0_c_double, status, detail)
    if (status /= COSMO_OK) then
        print "(a)", "error: " // cosmo_error_kind_name(status) // ": " &
                // cosmo_detail_field(detail) // ": " // cosmo_detail_reason(detail)
    end if
end program distances
