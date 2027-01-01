!> Settings of the library: a block that the library owns, the keys, the config text and the functions that use them.
!>
!> Each function has an optional status (0 is success) and an optional detail.
!> On an error the result is NaN (or empty) and the program continues. A key is a text; trailing blanks are ignored.
!> A settings value must be made with settings_default before any other call.
module ricemath_cosmo_settings
    use, intrinsic :: iso_c_binding, only: c_char, c_double, c_int32_t, c_int64_t, c_null_char, c_size_t
    use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
    use ricemath_cosmo, only: cosmo_params, cosmo_error_detail, COSMO_INVALID_INPUT
    implicit none
    private

    !> The settings block. The library reads and writes the words; do not change them by hand.
    type, public :: cosmo_settings
        integer(c_int64_t), allocatable :: block(:)
    end type cosmo_settings

    !> The facts of one key of the settings.
    type, bind(c), public :: cosmo_key_info
        integer(c_int32_t) :: has_default
        real(c_double) :: default_value, min, max
        integer(c_int32_t) :: min_open
        character(kind=c_char) :: key(48), unit(32), default_name(64), citation(160), locator(64), text(192)
    end type cosmo_key_info

    public :: settings_default, settings_get, settings_set, settings_set_with_sd, settings_set_named
    public :: settings_apply_yaml, settings_yaml, settings_fingerprint, settings_validate
    public :: settings_info_count, settings_info, settings_cosmology

    public :: settings_comoving_distance
    public :: settings_luminosity_distance
    public :: settings_angular_diameter_distance
    public :: settings_distance_modulus
    public :: settings_lookback_time
    public :: settings_age
    public :: settings_proper_kpc_per_arcsec
    public :: settings_luminosity_erg_s
    public :: settings_halo_radius_kpc
    public :: settings_halo_mass_msun
    public :: settings_halo_concentration
    public :: settings_halo_multiplicity

    interface
    function c_size() bind(c, name="rm_cosmo_settings_size") result(n)
        import :: c_size_t
        integer(c_size_t) :: n
    end function

    function c_align() bind(c, name="rm_cosmo_settings_align") result(n)
        import :: c_size_t
        integer(c_size_t) :: n
    end function

    function c_default(block) bind(c, name="rm_cosmo_settings_default") result(code)
        import :: c_int32_t, c_int64_t
        integer(c_int64_t), intent(inout) :: block(*)
        integer(c_int32_t) :: code
    end function

    function c_get(block, key, out, detail) bind(c, name="rm_cosmo_settings_get") result(code)
        import :: c_int32_t, c_int64_t, c_char, c_double, cosmo_error_detail
        integer(c_int64_t), intent(inout) :: block(*)
        character(kind=c_char), intent(in) :: key(*)
        real(c_double), intent(out) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_set(block, key, value, detail) bind(c, name="rm_cosmo_settings_set") result(code)
        import :: c_int32_t, c_int64_t, c_char, c_double, cosmo_error_detail
        integer(c_int64_t), intent(inout) :: block(*)
        character(kind=c_char), intent(in) :: key(*)
        real(c_double), value :: value
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_set_with_sd(block, key, value, sd, detail) &
            bind(c, name="rm_cosmo_settings_set_with_sd") result(code)
        import :: c_int32_t, c_int64_t, c_char, c_double, cosmo_error_detail
        integer(c_int64_t), intent(inout) :: block(*)
        character(kind=c_char), intent(in) :: key(*)
        real(c_double), value :: value, sd
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_set_named(block, key, name, detail) bind(c, name="rm_cosmo_settings_set_named") result(code)
        import :: c_int32_t, c_int64_t, c_char, cosmo_error_detail
        integer(c_int64_t), intent(inout) :: block(*)
        character(kind=c_char), intent(in) :: key(*), name(*)
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_apply_yaml(block, text, applied, detail) &
            bind(c, name="rm_cosmo_settings_apply_yaml") result(code)
        import :: c_int32_t, c_int64_t, c_char, c_size_t, cosmo_error_detail
        integer(c_int64_t), intent(inout) :: block(*)
        character(kind=c_char), intent(in) :: text(*)
        integer(c_size_t), intent(out) :: applied
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_yaml(block, buffer, capacity, needed, detail) bind(c, name="rm_cosmo_settings_yaml") result(code)
        import :: c_int32_t, c_int64_t, c_char, c_size_t, cosmo_error_detail
        integer(c_int64_t), intent(inout) :: block(*)
        character(kind=c_char), intent(inout) :: buffer(*)
        integer(c_size_t), value :: capacity
        integer(c_size_t), intent(out) :: needed
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_fingerprint(block, out, detail) bind(c, name="rm_cosmo_settings_fingerprint") result(code)
        import :: c_int32_t, c_int64_t, cosmo_error_detail
        integer(c_int64_t), intent(inout) :: block(*)
        integer(c_int64_t), intent(out) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_validate(block, detail) bind(c, name="rm_cosmo_settings_validate") result(code)
        import :: c_int32_t, c_int64_t, cosmo_error_detail
        integer(c_int64_t), intent(inout) :: block(*)
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_info_count() bind(c, name="rm_cosmo_settings_info_count") result(n)
        import :: c_size_t
        integer(c_size_t) :: n
    end function

    function c_info(index, out, detail) bind(c, name="rm_cosmo_settings_info") result(code)
        import :: c_int32_t, c_size_t, cosmo_key_info, cosmo_error_detail
        integer(c_size_t), value :: index
        type(cosmo_key_info), intent(out) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_cosmology(block, out, detail) bind(c, name="rm_cosmo_settings_cosmology") result(code)
        import :: c_int32_t, c_int64_t, cosmo_params, cosmo_error_detail
        integer(c_int64_t), intent(inout) :: block(*)
        type(cosmo_params), intent(inout) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_comoving_distance(block, z, out, detail) &
            bind(c, name="rm_cosmo_settings_comoving_distance") result(code)
        import :: c_int32_t, c_int64_t, c_double, cosmo_error_detail
        integer(c_int64_t), intent(inout) :: block(*)
        real(c_double), value :: z
        real(c_double), intent(out) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_luminosity_distance(block, z, out, detail) &
            bind(c, name="rm_cosmo_settings_luminosity_distance") result(code)
        import :: c_int32_t, c_int64_t, c_double, cosmo_error_detail
        integer(c_int64_t), intent(inout) :: block(*)
        real(c_double), value :: z
        real(c_double), intent(out) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_angular_diameter_distance(block, z, out, detail) &
            bind(c, name="rm_cosmo_settings_angular_diameter_distance") result(code)
        import :: c_int32_t, c_int64_t, c_double, cosmo_error_detail
        integer(c_int64_t), intent(inout) :: block(*)
        real(c_double), value :: z
        real(c_double), intent(out) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_distance_modulus(block, z, out, detail) &
            bind(c, name="rm_cosmo_settings_distance_modulus") result(code)
        import :: c_int32_t, c_int64_t, c_double, cosmo_error_detail
        integer(c_int64_t), intent(inout) :: block(*)
        real(c_double), value :: z
        real(c_double), intent(out) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_lookback_time(block, z, out, detail) &
            bind(c, name="rm_cosmo_settings_lookback_time") result(code)
        import :: c_int32_t, c_int64_t, c_double, cosmo_error_detail
        integer(c_int64_t), intent(inout) :: block(*)
        real(c_double), value :: z
        real(c_double), intent(out) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_age(block, z, out, detail) &
            bind(c, name="rm_cosmo_settings_age") result(code)
        import :: c_int32_t, c_int64_t, c_double, cosmo_error_detail
        integer(c_int64_t), intent(inout) :: block(*)
        real(c_double), value :: z
        real(c_double), intent(out) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_proper_kpc_per_arcsec(block, z, out, detail) &
            bind(c, name="rm_cosmo_settings_proper_kpc_per_arcsec") result(code)
        import :: c_int32_t, c_int64_t, c_double, cosmo_error_detail
        integer(c_int64_t), intent(inout) :: block(*)
        real(c_double), value :: z
        real(c_double), intent(out) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_luminosity_erg_s(block, x, y, out, detail) &
            bind(c, name="rm_cosmo_settings_luminosity_erg_s") result(code)
        import :: c_int32_t, c_int64_t, c_double, cosmo_error_detail
        integer(c_int64_t), intent(inout) :: block(*)
        real(c_double), value :: x, y
        real(c_double), intent(out) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_halo_radius_kpc(block, x, y, out, detail) &
            bind(c, name="rm_cosmo_settings_halo_radius_kpc") result(code)
        import :: c_int32_t, c_int64_t, c_double, cosmo_error_detail
        integer(c_int64_t), intent(inout) :: block(*)
        real(c_double), value :: x, y
        real(c_double), intent(out) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_halo_mass_msun(block, x, y, out, detail) &
            bind(c, name="rm_cosmo_settings_halo_mass_msun") result(code)
        import :: c_int32_t, c_int64_t, c_double, cosmo_error_detail
        integer(c_int64_t), intent(inout) :: block(*)
        real(c_double), value :: x, y
        real(c_double), intent(out) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_halo_concentration(block, x, y, out, detail) &
            bind(c, name="rm_cosmo_settings_halo_concentration") result(code)
        import :: c_int32_t, c_int64_t, c_double, cosmo_error_detail
        integer(c_int64_t), intent(inout) :: block(*)
        real(c_double), value :: x, y
        real(c_double), intent(out) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    function c_halo_multiplicity(block, x, y, out, detail) &
            bind(c, name="rm_cosmo_settings_halo_multiplicity") result(code)
        import :: c_int32_t, c_int64_t, c_double, cosmo_error_detail
        integer(c_int64_t), intent(inout) :: block(*)
        real(c_double), value :: x, y
        real(c_double), intent(out) :: out
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code
    end function

    end interface

contains

    !> The default settings. The block is made here.
    function settings_default(status) result(out)
        integer, intent(out), optional :: status
        type(cosmo_settings) :: out
        integer(c_int32_t) :: code
        integer :: words

        words = int((c_size() + 7_c_size_t) / 8_c_size_t)
        allocate (out%block(words))
        out%block = 0
        code = COSMO_INVALID_INPUT
        if (c_align() <= 8_c_size_t) code = c_default(out%block)
        if (present(status)) status = int(code)
    end function settings_default

    !> The value of a key.
    function settings_get(settings, key, status, detail) result(out)
        type(cosmo_settings), intent(inout) :: settings
        character(len=*), intent(in) :: key
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_get(settings%block, trim(key) // c_null_char, out, detail)
        if (present(status)) status = int(code)
    end function settings_get

    !> Set a key to a value.
    subroutine settings_set(settings, key, value, status, detail)
        type(cosmo_settings), intent(inout) :: settings
        character(len=*), intent(in) :: key
        real(c_double), intent(in) :: value
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code

        code = c_set(settings%block, trim(key) // c_null_char, value, detail)
        if (present(status)) status = int(code)
    end subroutine settings_set

    !> Set a key to a value with its standard deviation.
    subroutine settings_set_with_sd(settings, key, value, std_dev, status, detail)
        type(cosmo_settings), intent(inout) :: settings
        character(len=*), intent(in) :: key
        real(c_double), intent(in) :: value, std_dev
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code

        code = c_set_with_sd(settings%block, trim(key) // c_null_char, value, std_dev, detail)
        if (present(status)) status = int(code)
    end subroutine settings_set_with_sd

    !> Set a key to the value of a named set.
    subroutine settings_set_named(settings, key, name, status, detail)
        type(cosmo_settings), intent(inout) :: settings
        character(len=*), intent(in) :: key, name
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code

        code = c_set_named(settings%block, trim(key) // c_null_char, trim(name) // c_null_char, detail)
        if (present(status)) status = int(code)
    end subroutine settings_set_named

    !> Apply config text. applied is the count of keys that the text set. On an error nothing changes.
    subroutine settings_apply_yaml(settings, text, applied, status, detail)
        type(cosmo_settings), intent(inout) :: settings
        character(len=*), intent(in) :: text
        integer, intent(out) :: applied
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_size_t) :: count
        integer(c_int32_t) :: code

        count = 0
        code = c_apply_yaml(settings%block, text // c_null_char, count, detail)
        applied = int(count)
        if (present(status)) status = int(code)
    end subroutine settings_apply_yaml

    !> The config text of the settings.
    function settings_yaml(settings, status, detail) result(text)
        type(cosmo_settings), intent(inout) :: settings
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        character(len=:), allocatable :: text
        character(kind=c_char), allocatable :: buffer(:)
        integer(c_size_t) :: needed, again, capacity
        integer(c_int32_t) :: code
        integer :: i

        text = ""
        allocate (buffer(1))
        needed = 0
        code = c_yaml(settings%block, buffer, 0_c_size_t, needed, detail)
        if (present(status)) status = int(code)
        deallocate (buffer)
        allocate (buffer(int(needed) + 1))
        buffer = c_null_char
        capacity = needed + 1_c_size_t
        again = 0
        code = c_yaml(settings%block, buffer, capacity, again, detail)
        if (present(status)) status = int(code)
        if (code /= 0) return
        do i = 1, int(needed)
            text = text // buffer(i)
        end do
    end function settings_yaml

    !> The fingerprint of the settings (the 64 bits of the library number, as a signed integer).
    function settings_fingerprint(settings, status, detail) result(out)
        type(cosmo_settings), intent(inout) :: settings
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int64_t) :: out
        integer(c_int32_t) :: code

        out = 0
        code = c_fingerprint(settings%block, out, detail)
        if (present(status)) status = int(code)
    end function settings_fingerprint

    !> Check that the settings are consistent. The status is 0 when they are.
    subroutine settings_validate(settings, status, detail)
        type(cosmo_settings), intent(inout) :: settings
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        integer(c_int32_t) :: code

        code = c_validate(settings%block, detail)
        if (present(status)) status = int(code)
    end subroutine settings_validate

    !> The count of the keys.
    function settings_info_count() result(n)
        integer :: n

        n = int(c_info_count())
    end function settings_info_count

    !> The facts of the key with this index (1 to settings_info_count).
    function settings_info(index, status, detail) result(out)
        integer, intent(in) :: index
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        type(cosmo_key_info) :: out
        integer(c_int32_t) :: code

        out%has_default = 0
        out%min_open = 0
        out%default_value = ieee_value(out%default_value, ieee_quiet_nan)
        out%min = out%default_value
        out%max = out%default_value
        code = c_info(int(index - 1, c_size_t), out, detail)
        if (present(status)) status = int(code)
    end function settings_info

    !> The model parameters of the settings.
    function settings_cosmology(settings, status, detail) result(out)
        type(cosmo_settings), intent(inout) :: settings
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        type(cosmo_params) :: out
        integer(c_int32_t) :: code

        code = c_cosmology(settings%block, out, detail)
        if (present(status)) status = int(code)
    end function settings_cosmology

    function settings_comoving_distance(settings, z, status, detail) result(out)
        type(cosmo_settings), intent(inout) :: settings
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_comoving_distance(settings%block, z, out, detail)
        if (present(status)) status = int(code)
    end function settings_comoving_distance

    function settings_luminosity_distance(settings, z, status, detail) result(out)
        type(cosmo_settings), intent(inout) :: settings
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_luminosity_distance(settings%block, z, out, detail)
        if (present(status)) status = int(code)
    end function settings_luminosity_distance

    function settings_angular_diameter_distance(settings, z, status, detail) result(out)
        type(cosmo_settings), intent(inout) :: settings
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_angular_diameter_distance(settings%block, z, out, detail)
        if (present(status)) status = int(code)
    end function settings_angular_diameter_distance

    function settings_distance_modulus(settings, z, status, detail) result(out)
        type(cosmo_settings), intent(inout) :: settings
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_distance_modulus(settings%block, z, out, detail)
        if (present(status)) status = int(code)
    end function settings_distance_modulus

    function settings_lookback_time(settings, z, status, detail) result(out)
        type(cosmo_settings), intent(inout) :: settings
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_lookback_time(settings%block, z, out, detail)
        if (present(status)) status = int(code)
    end function settings_lookback_time

    function settings_age(settings, z, status, detail) result(out)
        type(cosmo_settings), intent(inout) :: settings
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_age(settings%block, z, out, detail)
        if (present(status)) status = int(code)
    end function settings_age

    function settings_proper_kpc_per_arcsec(settings, z, status, detail) result(out)
        type(cosmo_settings), intent(inout) :: settings
        real(c_double), intent(in) :: z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_proper_kpc_per_arcsec(settings%block, z, out, detail)
        if (present(status)) status = int(code)
    end function settings_proper_kpc_per_arcsec

    function settings_luminosity_erg_s(settings, z, flux, status, detail) result(out)
        type(cosmo_settings), intent(inout) :: settings
        real(c_double), intent(in) :: z, flux
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_luminosity_erg_s(settings%block, z, flux, out, detail)
        if (present(status)) status = int(code)
    end function settings_luminosity_erg_s

    function settings_halo_radius_kpc(settings, z, mass_msun, status, detail) result(out)
        type(cosmo_settings), intent(inout) :: settings
        real(c_double), intent(in) :: z, mass_msun
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_halo_radius_kpc(settings%block, z, mass_msun, out, detail)
        if (present(status)) status = int(code)
    end function settings_halo_radius_kpc

    function settings_halo_mass_msun(settings, z, radius_kpc, status, detail) result(out)
        type(cosmo_settings), intent(inout) :: settings
        real(c_double), intent(in) :: z, radius_kpc
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_halo_mass_msun(settings%block, z, radius_kpc, out, detail)
        if (present(status)) status = int(code)
    end function settings_halo_mass_msun

    function settings_halo_concentration(settings, mass_msun, z, status, detail) result(out)
        type(cosmo_settings), intent(inout) :: settings
        real(c_double), intent(in) :: mass_msun, z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_halo_concentration(settings%block, mass_msun, z, out, detail)
        if (present(status)) status = int(code)
    end function settings_halo_concentration

    function settings_halo_multiplicity(settings, sigma, z, status, detail) result(out)
        type(cosmo_settings), intent(inout) :: settings
        real(c_double), intent(in) :: sigma, z
        integer, intent(out), optional :: status
        type(cosmo_error_detail), intent(out), optional :: detail
        real(c_double) :: out
        integer(c_int32_t) :: code

        out = ieee_value(out, ieee_quiet_nan)
        code = c_halo_multiplicity(settings%block, sigma, z, out, detail)
        if (present(status)) status = int(code)
    end function settings_halo_multiplicity

end module ricemath_cosmo_settings
