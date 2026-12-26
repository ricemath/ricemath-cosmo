function out = survey_comoving_volume(c, z1, z2, area_deg2)
    % SURVEY_COMOVING_VOLUME  The C library function rm_cosmo_survey_comoving_volume (survey comoving volume).
    %   out = ricemath.cosmo.survey_comoving_volume(c, z1, z2, area_deg2)
    %
    % Inputs:
    %   c  scalar struct of model fields h0 (km/s/Mpc), om0, ode0, t_cmb0 (K),
    %      n_eff, w0, wa, kind (0 flat, 1 curved),
    %      dark_energy (0 lambda, 1 w, 2 w0wa);
    %      a missing field is 0.
    %   z1  real array, dimensionless; a scalar is broadcast.
    %   z2  real array, dimensionless; a scalar is broadcast.
    %   area_deg2  real array, dimensionless; a scalar is broadcast.
    % Outputs:
    %   out  array of the input shape, unit: Mpc^3.
    %   A single input gives single (the _f32 export).
    % Errors: ricemath:cosmo:<kind name> with the error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cosmo_call('survey_comoving_volume', c, z1, z2, area_deg2);
end
