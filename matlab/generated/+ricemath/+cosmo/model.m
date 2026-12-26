function out = model(c)
    % MODEL  The C library function rm_cosmo_model (model).
    %   out = ricemath.cosmo.model(c)
    %
    % Inputs:
    %   c  scalar struct of model fields h0 (km/s/Mpc), om0, ode0, t_cmb0 (K),
    %      n_eff, w0, wa, kind (0 flat, 1 curved),
    %      dark_energy (0 lambda, 1 w, 2 w0wa);
    %      a missing field is 0.
    % Outputs:
    %   out  struct with the C fields h0, om0, ode0, ogamma0, onu0, or0, ok0, flat.
    %   A single input gives single (the _f32 export).
    % Errors: ricemath:cosmo:<kind name> with the error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cosmo_call('model', c);
end
