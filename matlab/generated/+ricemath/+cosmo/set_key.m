function out = set_key(index)
    % SET_KEY  The C library function rm_cosmo_set_key (0-based key lookup).
    %   out = ricemath.cosmo.set_key(index)
    % Outputs: char vector, the set key.
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cosmo_mex('set_key', double(index));
end
