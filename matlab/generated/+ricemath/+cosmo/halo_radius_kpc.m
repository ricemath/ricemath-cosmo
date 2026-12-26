function out = halo_radius_kpc(c, z, mass_msun, overdensity)
    % HALO_RADIUS_KPC  The C library function rm_cosmo_halo_radius_kpc (halo radius kpc).
    %   out = ricemath.cosmo.halo_radius_kpc(c, z, mass_msun, overdensity)
    %
    % Inputs:
    %   c  scalar struct of model fields h0 (km/s/Mpc), om0, ode0, t_cmb0 (K),
    %      n_eff, w0, wa, kind (0 flat, 1 curved),
    %      dark_energy (0 lambda, 1 w, 2 w0wa);
    %      a missing field is 0.
    %   z  real array, dimensionless; a scalar is broadcast.
    %   mass_msun  real array, dimensionless; a scalar is broadcast.
    %   overdensity  real array, dimensionless; a scalar is broadcast.
    % Outputs:
    %   out  array of the input shape, unit: kpc.
    % A settings value (ricemath.cosmo.settings) may replace c: the model and the
    %   choices come from the settings, and the arguments after the first 2
    %   are not used.
    %   A single input gives single (the _f32 export).
    % Errors: ricemath:cosmo:<kind name> with the error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    if isstruct(c) && isfield(c, 'rm_settings')
        out = ricemath_cosmo_settings('call', c, 'halo_radius_kpc', z, mass_msun);
        return
    end
    out = ricemath_cosmo_call('halo_radius_kpc', c, z, mass_msun, overdensity);
end
