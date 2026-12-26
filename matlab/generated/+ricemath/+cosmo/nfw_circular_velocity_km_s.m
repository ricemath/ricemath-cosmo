function out = nfw_circular_velocity_km_s(c, mass_msun, radius_kpc, concentration, r_kpc)
    % NFW_CIRCULAR_VELOCITY_KM_S  The C library function rm_cosmo_nfw_circular_velocity_km_s (nfw circular velocity km s).
    %   out = ricemath.cosmo.nfw_circular_velocity_km_s(c, mass_msun, radius_kpc, concentration, r_kpc)
    %
    % Inputs:
    %   c  scalar struct of model fields h0 (km/s/Mpc), om0, ode0, t_cmb0 (K),
    %      n_eff, w0, wa, kind (0 flat, 1 curved),
    %      dark_energy (0 lambda, 1 w, 2 w0wa);
    %      a missing field is 0.
    %      This function takes no model: c is unused.
    %   mass_msun  real array, dimensionless; a scalar is broadcast.
    %   radius_kpc  real array, dimensionless; a scalar is broadcast.
    %   concentration  real array, dimensionless; a scalar is broadcast.
    %   r_kpc  real array, dimensionless; a scalar is broadcast.
    % Outputs:
    %   out  array of the input shape, unit: km/s.
    %   A single input gives single (the _f32 export).
    % Errors: ricemath:cosmo:<kind name> with the error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cosmo_call('nfw_circular_velocity_km_s', c, mass_msun, radius_kpc, concentration, r_kpc);
end
