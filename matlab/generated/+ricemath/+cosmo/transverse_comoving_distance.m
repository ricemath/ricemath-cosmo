function out = transverse_comoving_distance(c, z)
    % TRANSVERSE_COMOVING_DISTANCE  The C library function rm_cosmo_transverse_comoving_distance (transverse comoving distance).
    %   out = ricemath.cosmo.transverse_comoving_distance(c, z)
    %
    % Inputs:
    %   c  scalar struct of model fields h0 (km/s/Mpc), om0, ode0, t_cmb0 (K),
    %      n_eff, w0, wa, kind (0 flat, 1 curved),
    %      dark_energy (0 lambda, 1 w, 2 w0wa);
    %      a missing field is 0.
    %   z  real array, dimensionless; a scalar is broadcast.
    % Outputs:
    %   out  array of the input shape, unit: Mpc.
    %   A single input gives single (the _f32 export).
    % Errors: ricemath:cosmo:<kind name> with the error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cosmo_call('transverse_comoving_distance', c, z);
end
