function out = recombination_redshift_hs96(c, baryon_h2, matter_h2, varargin)
    % RECOMBINATION_REDSHIFT_HS96  The C library function rm_cosmo_recombination_redshift_hs96 (recombination redshift hs96).
    %   out = ricemath.cosmo.recombination_redshift_hs96(c, baryon_h2, matter_h2)
    %
    % Inputs:
    %   c  scalar struct of model fields h0 (km/s/Mpc), om0, ode0, t_cmb0 (K),
    %      n_eff, w0, wa, kind (0 flat, 1 curved),
    %      dark_energy (0 lambda, 1 w, 2 w0wa);
    %      a missing field is 0.
    %      This function takes no model: c is unused.
    %   baryon_h2  real array, dimensionless; a scalar is broadcast.
    %   matter_h2  real array, dimensionless; a scalar is broadcast.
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
    out = ricemath_cosmo_call('recombination_redshift_hs96', c, baryon_h2, matter_h2, varargin{:});
end
