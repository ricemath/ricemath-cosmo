function out = band_luminosity_erg_s(c, z, flux_erg_s_cm2, photon_index)
    % BAND_LUMINOSITY_ERG_S  The C library function rm_cosmo_band_luminosity_erg_s (band luminosity erg s).
    %   out = ricemath.cosmo.band_luminosity_erg_s(c, z, flux_erg_s_cm2, photon_index)
    %
    % Inputs:
    %   c  scalar struct of model fields h0 (km/s/Mpc), om0, ode0, t_cmb0 (K),
    %      n_eff, w0, wa, kind (0 flat, 1 curved),
    %      dark_energy (0 lambda, 1 w, 2 w0wa);
    %      a missing field is 0.
    %   z  real array, dimensionless; a scalar is broadcast.
    %   flux_erg_s_cm2  real array, dimensionless; a scalar is broadcast.
    %   photon_index  real array, dimensionless; a scalar is broadcast.
    % Outputs:
    %   out  array of the input shape, unit: erg/s.
    %   A single input gives single (the _f32 export).
    % Errors: ricemath:cosmo:<kind name> with the error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cosmo_call('band_luminosity_erg_s', c, z, flux_erg_s_cm2, photon_index);
end
