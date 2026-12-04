% EXAMPLE  Distances, times, density, and inverse redshift in a flat Lambda model.
% Copyright (c) 2026 Kevin J. Rice
c = struct('h0', 67.5, 'om0', 0.31, 't_cmb0', 2.725, 'n_eff', 3.046);
fprintf('luminosity distance at z 1: %.12g Mpc\n', ...
        ricemath.cosmo.luminosity_distance(c, 1));
fprintf('age at z 1: %.12g Gyr\n', ricemath.cosmo.age(c, 1));
fprintf('matter density parameter at z 1: %.12g\n', ricemath.cosmo.omega_matter(c, 1));
fprintf('redshift at age 5 Gyr: %.12g\n', ricemath.cosmo.redshift_at_age(c, 5));
fprintf('single luminosity distance at z 1: %.12g Mpc\n', ...
        ricemath.cosmo.luminosity_distance(c, single(1)));
[value, err] = ricemath_cosmo_call('distance_modulus', c, 0);
fprintf('distance modulus at z 0: status %.12g (%s): %s\n', ...
        err.status, err.kind_name, err.reason);
