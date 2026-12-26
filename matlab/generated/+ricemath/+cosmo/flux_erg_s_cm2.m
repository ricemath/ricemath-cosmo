function out = flux_erg_s_cm2(c, z, luminosity_erg_s)
    % FLUX_ERG_S_CM2  The C library function rm_cosmo_flux_erg_s_cm2 (flux erg s cm2).
    %   out = ricemath.cosmo.flux_erg_s_cm2(c, z, luminosity_erg_s)
    %
    % Inputs:
    %   c  scalar struct of model fields h0 (km/s/Mpc), om0, ode0, t_cmb0 (K),
    %      n_eff, w0, wa, kind (0 flat, 1 curved),
    %      dark_energy (0 lambda, 1 w, 2 w0wa);
    %      a missing field is 0.
    %   z  real array, dimensionless; a scalar is broadcast.
    %   luminosity_erg_s  real array, dimensionless; a scalar is broadcast.
    % Outputs:
    %   out  array of the input shape, unit: erg/s/cm^2.
    %   A single input gives single (the _f32 export).
    % Errors: ricemath:cosmo:<kind name> with the error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cosmo_call('flux_erg_s_cm2', c, z, luminosity_erg_s);
end
