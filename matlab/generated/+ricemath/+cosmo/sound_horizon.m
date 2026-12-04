function out = sound_horizon(c, ob0, z)
    % SOUND_HORIZON  The C library function rm_cosmo_sound_horizon (sound horizon).
    %   out = ricemath.cosmo.sound_horizon(c, ob0, z)
    %
    % Inputs:
    %   c  scalar struct of model fields h0 (km/s/Mpc), om0, ode0, t_cmb0 (K),
    %      n_eff, w0, wa, kind (0 flat, 1 curved),
    %      dark_energy (0 lambda, 1 w, 2 w0wa);
    %      a missing field is 0.
    %   ob0  real array, dimensionless; a scalar is broadcast.
    %   z  real array, dimensionless; a scalar is broadcast.
    % Outputs:
    %   out  array of the input shape, unit: Mpc.
    %   A single input gives single (the _f32 export).
    % Errors: ricemath:cosmo:<kind name> with the error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cosmo_call('sound_horizon', c, ob0, z);
end
