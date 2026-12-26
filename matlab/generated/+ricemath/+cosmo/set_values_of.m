function out = set_values_of(key)
    % SET_VALUES_OF  The C library function rm_cosmo_set_values_of.
    %   out = ricemath.cosmo.set_values_of(key)
    % Outputs: struct of published values and errors; NaN when optional field is absent.
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cosmo_mex('set_values_of', char(key));
end
