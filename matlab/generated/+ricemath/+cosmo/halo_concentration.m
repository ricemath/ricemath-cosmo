function out = halo_concentration(key, mass_msun_per_h, z)
    % HALO_CONCENTRATION  The C library function rm_cosmo_halo_concentration (halo concentration).
    %   out = ricemath.cosmo.halo_concentration(key, mass_msun_per_h, z)
    % Inputs: key (char vector), two real arrays (scalar broadcast).
    % Outputs: array of the input shape, dimensionless; single when any input is single.
    % A settings value (ricemath.cosmo.settings) may replace key: the relation then
    %   comes from the settings.
    % Errors: ricemath:cosmo:<kind name> with the error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    if isstruct(key) && isfield(key, 'rm_settings')
        out = ricemath_cosmo_settings('call', key, 'halo_concentration', mass_msun_per_h, z);
        return
    end
    use_single = isa(mass_msun_per_h, 'single') || isa(z, 'single');
    out = ricemath_cosmo_mex('halo_concentration', double(use_single), char(key), ...
        double(mass_msun_per_h), double(z));
    if use_single
        out = single(out);
    end
end
