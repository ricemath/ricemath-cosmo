function out = angular_diameter_distance(c, z, varargin)
    % ANGULAR_DIAMETER_DISTANCE  The C library function rm_cosmo_angular_diameter_distance (angular diameter distance).
    %   out = ricemath.cosmo.angular_diameter_distance(c, z)
    %
    % Inputs:
    %   c  scalar struct of model fields h0 (km/s/Mpc), om0, ode0, t_cmb0 (K),
    %      n_eff, w0, wa, kind (0 flat, 1 curved),
    %      dark_energy (0 lambda, 1 w, 2 w0wa);
    %      a missing field is 0.
    %   z  real array, dimensionless; a scalar is broadcast.
    % Outputs:
    %   out  array of the input shape, unit: Mpc.
    % A scalar struct with fields value and std_dev may replace a number; then
    %   out is a struct with value, std_dev, gradient (1 by n, argument order)
    %   and unavailable (cell of reasons). Inputs are independent unless a last
    %   argument, a square correlation matrix over the model fields and the
    %   arguments, links them.
    % A settings value (ricemath.cosmo.settings) may replace c: the model and the
    %   choices come from the settings, and the arguments after the first 1
    %   are not used.
    %   A single input gives single (the _f32 export).
    % Errors: ricemath:cosmo:<kind name> with the error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    if isstruct(c) && isfield(c, 'rm_settings')
        out = ricemath_cosmo_settings('call', c, 'angular_diameter_distance', z);
        return
    end
    out = ricemath_cosmo_call('angular_diameter_distance', c, z, varargin{:});
end
