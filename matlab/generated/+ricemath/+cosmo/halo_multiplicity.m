function out = halo_multiplicity(key, sigma, z)
    % HALO_MULTIPLICITY  The C library function rm_cosmo_halo_multiplicity (halo multiplicity).
    %   out = ricemath.cosmo.halo_multiplicity(key, sigma, z)
    % Inputs: key (char vector), two real arrays (scalar broadcast).
    % Outputs: array of the input shape, dimensionless; single when any input is single.
    % Errors: ricemath:cosmo:<kind name> with the error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    use_single = isa(sigma, 'single') || isa(z, 'single');
    out = ricemath_cosmo_mex('halo_multiplicity', double(use_single), char(key), ...
        double(sigma), double(z));
    if use_single
        out = single(out);
    end
end
