function out = nfw_convert_concentration(c, concentration, overdensity_from, overdensity_to)
    % NFW_CONVERT_CONCENTRATION  The C library function rm_cosmo_nfw_convert_concentration (nfw convert concentration).
    %   out = ricemath.cosmo.nfw_convert_concentration(c, concentration, overdensity_from, overdensity_to)
    %
    % Inputs:
    %   c  scalar struct of model fields h0 (km/s/Mpc), om0, ode0, t_cmb0 (K),
    %      n_eff, w0, wa, kind (0 flat, 1 curved),
    %      dark_energy (0 lambda, 1 w, 2 w0wa);
    %      a missing field is 0.
    %      This function takes no model: c is unused.
    %   concentration  real array, dimensionless; a scalar is broadcast.
    %   overdensity_from  real array, dimensionless; a scalar is broadcast.
    %   overdensity_to  real array, dimensionless; a scalar is broadcast.
    % Outputs:
    %   out  array of the input shape, unit: dimensionless.
    %   A single input gives single (the _f32 export).
    % Errors: ricemath:cosmo:<kind name> with the error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cosmo_call('nfw_convert_concentration', c, concentration, overdensity_from, overdensity_to);
end
