function out = halo_multiplicity(key, sigma, z)
    % HALO_MULTIPLICITY  The C library function rm_cosmo_halo_multiplicity (halo multiplicity).
    %   out = ricemath.cosmo.halo_multiplicity(key, sigma, z)
    % Inputs: key (char vector), two real arrays (scalar broadcast).
    % Outputs: array of the input shape, dimensionless; single when any input is single.
    % A settings value (ricemath.cosmo.settings) may replace key: the relation then
    %   comes from the settings.
    % Errors: ricemath:cosmo:<kind name> with the error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    if isstruct(key) && isfield(key, 'rm_settings')
        out = ricemath_cosmo_settings('call', key, 'halo_multiplicity', sigma, z);
        return
    end
    use_single = isa(sigma, 'single') || isa(z, 'single');
    out = ricemath_cosmo_mex('halo_multiplicity', double(use_single), char(key), ...
        double(sigma), double(z));
    if use_single
        out = single(out);
    end
end
