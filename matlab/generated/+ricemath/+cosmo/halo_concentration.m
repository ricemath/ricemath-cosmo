function out = halo_concentration(key, mass_msun_per_h, z)
    % HALO_CONCENTRATION  The C library function rm_cosmo_halo_concentration (halo concentration).
    %   out = ricemath.cosmo.halo_concentration(key, mass_msun_per_h, z)
    % Inputs: key (char vector), two real arrays (scalar broadcast).
    % Outputs: array of the input shape, dimensionless; single when any input is single.
    % Errors: ricemath:cosmo:<kind name> with the error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    use_single = isa(mass_msun_per_h, 'single') || isa(z, 'single');
    out = ricemath_cosmo_mex('halo_concentration', double(use_single), char(key), ...
        double(mass_msun_per_h), double(z));
    if use_single
        out = single(out);
    end
end
