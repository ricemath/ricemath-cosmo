function out = transfer_eh98_nowiggle(c, k, omega_m, omega_b, h, t_cmb, varargin)
    % TRANSFER_EH98_NOWIGGLE  The C library function rm_cosmo_transfer_eh98_nowiggle (transfer eh98 nowiggle).
    %   out = ricemath.cosmo.transfer_eh98_nowiggle(c, k, omega_m, omega_b, h, t_cmb)
    %
    % Inputs:
    %   c  scalar struct of model fields h0 (km/s/Mpc), om0, ode0, t_cmb0 (K),
    %      n_eff, w0, wa, kind (0 flat, 1 curved),
    %      dark_energy (0 lambda, 1 w, 2 w0wa);
    %      a missing field is 0.
    %      This function takes no model: c is unused.
    %   k  real array, dimensionless; a scalar is broadcast.
    %   omega_m  real array, dimensionless; a scalar is broadcast.
    %   omega_b  real array, dimensionless; a scalar is broadcast.
    %   h  real array, dimensionless; a scalar is broadcast.
    %   t_cmb  real array, dimensionless; a scalar is broadcast.
    % Outputs:
    %   out  array of the input shape, unit: dimensionless.
    % A scalar struct with fields value and std_dev may replace a number; then
    %   out is a struct with value, std_dev, gradient (1 by n, argument order)
    %   and unavailable (cell of reasons). Inputs are independent unless a last
    %   argument, a square correlation matrix over the model fields and the
    %   arguments, links them.
    %   A single input gives single (the _f32 export).
    % Errors: ricemath:cosmo:<kind name> with the error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cosmo_call('transfer_eh98_nowiggle', c, k, omega_m, omega_b, h, t_cmb, varargin{:});
end
