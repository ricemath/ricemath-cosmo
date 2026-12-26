function out = set_params(key, use_radiation)
    % SET_PARAMS  The C library function rm_cosmo_set_params.
    %   out = ricemath.cosmo.set_params(key, use_radiation)
    % Outputs: scalar model struct for the named parameter set.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin < 2
        use_radiation = false;
    end
    out = ricemath_cosmo_mex('set_params', char(key), ...
        double(logical(use_radiation)));
end
