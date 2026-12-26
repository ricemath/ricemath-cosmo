function test_halo_sets()
    % TEST_HALO_SETS  Replay tests/data/halo.tsv and check sets, observers and errors.
    % Copyright (c) 2026 Kevin J. Rice
    test('test_halo_sets');
end

%!function got = eval_halo_row(fn, key, a, use_single)
%!  if use_single
%!    c = struct('h0', single(a(1)), 'om0', single(a(2)), 'kind', 0);
%!    b = single(a);
%!  else
%!    c = struct('h0', a(1), 'om0', a(2), 'kind', 0);
%!    b = a;
%!  end
%!  if strcmp(fn, 'virial_overdensity_bn98')
%!    got = ricemath.cosmo.virial_overdensity_bn98(c, b(3));
%!  elseif strcmp(fn, 'halo_radius_kpc')
%!    got = ricemath.cosmo.halo_radius_kpc(c, b(3), b(4), b(5));
%!  elseif strcmp(fn, 'halo_mass_msun')
%!    got = ricemath.cosmo.halo_mass_msun(c, b(3), b(4), b(5));
%!  elseif strcmp(fn, 'nfw_density_msun_kpc3')
%!    got = ricemath.cosmo.nfw_density_msun_kpc3(c, b(1), b(2), b(3), b(4));
%!  elseif strcmp(fn, 'nfw_enclosed_mass_msun')
%!    got = ricemath.cosmo.nfw_enclosed_mass_msun(c, b(1), b(2), b(3), b(4));
%!  elseif strcmp(fn, 'nfw_circular_velocity_km_s')
%!    got = ricemath.cosmo.nfw_circular_velocity_km_s(c, b(1), b(2), b(3), b(4));
%!  elseif strcmp(fn, 'nfw_potential_km2_s2')
%!    got = ricemath.cosmo.nfw_potential_km2_s2(c, b(1), b(2), b(3), b(4));
%!  elseif strcmp(fn, 'nfw_convert_concentration')
%!    got = ricemath.cosmo.nfw_convert_concentration(c, b(1), b(2), b(3));
%!  elseif strcmp(fn, 'halo_concentration')
%!    got = ricemath.cosmo.halo_concentration(key, b(1), b(2));
%!  else
%!    got = ricemath.cosmo.halo_multiplicity(key, b(1), b(2));
%!  end
%!endfunction

%!test
%! root = fullfile(fileparts(which('run_tests')), '..', '..');
%! lines = strsplit(fileread(fullfile(root, 'tests', 'data', 'halo.tsv')), '\n');
%! count = 0;
%! for k = 1:numel(lines)
%!   line = lines{k};
%!   if isempty(line) || line(1) == '#' || strncmp(line, 'function', 8)
%!     continue;
%!   end
%!   f = strsplit(line, '\t');
%!   if strcmp(f{1}, 'tinker_alpha')
%!     continue;
%!   end
%!   use_single = strcmp(f{2}, 'f32');
%!   a = zeros(1, 5);
%!   for j = 1:5
%!     a(j) = str2double(f{3 + j});
%!   end
%!   got = double(eval_halo_row(f{1}, f{3}, a, use_single));
%!   oracle = str2double(f{9});
%!   eps_val = 2^-52;
%!   if use_single
%!     eps_val = 2^-23;
%!   end
%!   bound = str2double(f{10}) * eps_val * abs(oracle);
%!   assert(abs(got - oracle) <= bound, sprintf('%s: got %.17g oracle %.17g', line, got, oracle));
%!   count = count + 1;
%! end
%! assert(count >= 200);

%!test
%! n = ricemath.cosmo.set_count();
%! assert(n >= 4);
%! keys = cell(1, n);
%! for k = 1:n
%!   keys{k} = ricemath.cosmo.set_key(k - 1);
%! end
%! assert(any(strcmp(keys, 'planck2018_ttteee_lowe_lensing')));
%! assert(any(strcmp(keys, 'wmap9_ecmb_bao_h0')));
%! v = ricemath.cosmo.set_values_of('planck2018_ttteee_lowe_lensing');
%! assert(abs(v.h0(1) - 67.36) < 1e-12);
%! c0 = ricemath.cosmo.set_params('planck2018_ttteee_lowe_lensing', false);
%! c1 = ricemath.cosmo.set_params('planck2018_ttteee_lowe_lensing', true);
%! assert(ricemath.cosmo.model(c0).or0 == 0);
%! assert(ricemath.cosmo.model(c1).or0 > 0);

%!test
%! c = struct('h0', 67.4, 'om0', 0.315, 'kind', 0);
%! s = ricemath.cosmo.proper_kpc_per_arcsec(c, 1.0);
%! assert(abs(s * 60 - ricemath.cosmo.proper_kpc_per_arcmin(c, 1.0)) < 1e-12);
%! assert(ricemath.cosmo.lookback_time_between(c, 0.5, 0.5) == 0);
%! dt = ricemath.cosmo.lookback_time(c, 2.0) - ricemath.cosmo.lookback_time(c, 0.5);
%! assert(abs(ricemath.cosmo.lookback_time_between(c, 0.5, 2.0) - dt) < 1e-12);
%! sky = 129600 / pi;
%! v = ricemath.cosmo.survey_comoving_volume(c, 0.5, 1.5, 1000);
%! assert(abs(v - ricemath.cosmo.comoving_volume_between(c, 0.5, 1.5) * (1000 / sky)) < 1e-9);
%! lum = ricemath.cosmo.luminosity_erg_s(c, 1.0, 1e-12);
%! assert(abs(ricemath.cosmo.flux_erg_s_cm2(c, 1.0, lum) - 1e-12) < 1e-24);
%! assert(abs(ricemath.cosmo.band_luminosity_erg_s(c, 1.0, 1e-12, 2.0) - lum) < 1e-12 * lum);

%!error id=ricemath:cosmo:invalid_input ricemath.cosmo.proper_kpc_per_arcsec(struct('h0', 70, 'om0', 0.3), -1)
%!error id=ricemath:cosmo:invalid_input ricemath.cosmo.lookback_time_between(struct('h0', 70, 'om0', 0.3), -1, 1)
%!error id=ricemath:cosmo:invalid_input ricemath.cosmo.survey_comoving_volume(struct('h0', 70, 'om0', 0.3), 0.5, 1.5, -1)
%!error id=ricemath:cosmo:invalid_input ricemath.cosmo.luminosity_erg_s(struct('h0', 70, 'om0', 0.3), -1, 1e-12)
%!error id=ricemath:cosmo:invalid_input ricemath.cosmo.flux_erg_s_cm2(struct('h0', 70, 'om0', 0.3), -1, 1e42)
%!error id=ricemath:cosmo:invalid_input ricemath.cosmo.band_luminosity_erg_s(struct('h0', 70, 'om0', 0.3), -1, 1e-12, 2)
%!error id=ricemath:cosmo:invalid_input ricemath.cosmo.virial_overdensity_bn98(struct('h0', 70, 'om0', 0.3), -1)
%!error id=ricemath:cosmo:invalid_input ricemath.cosmo.halo_radius_kpc(struct('h0', 70, 'om0', 0.3), 0, -1, 200)
%!error id=ricemath:cosmo:invalid_input ricemath.cosmo.halo_mass_msun(struct('h0', 70, 'om0', 0.3), 0, -1, 200)
%!error id=ricemath:cosmo:invalid_input ricemath.cosmo.nfw_density_msun_kpc3(struct(), -1, 200, 10, 10)
%!error id=ricemath:cosmo:invalid_input ricemath.cosmo.nfw_enclosed_mass_msun(struct(), -1, 200, 10, 10)
%!error id=ricemath:cosmo:invalid_input ricemath.cosmo.nfw_circular_velocity_km_s(struct(), -1, 200, 10, 10)
%!error id=ricemath:cosmo:invalid_input ricemath.cosmo.nfw_potential_km2_s2(struct(), -1, 200, 10, 10)
%!error id=ricemath:cosmo:invalid_input ricemath.cosmo.nfw_convert_concentration(struct(), -1, 200, 500)
%!error id=ricemath:cosmo:invalid_input ricemath.cosmo.halo_concentration('no_such_key', 1e12, 0)
%!error id=ricemath:cosmo:invalid_input ricemath.cosmo.halo_multiplicity('no_such_key', 1.0, 0)
%!error id=ricemath:cosmo:invalid_input ricemath.cosmo.set_key(999)
%!error id=ricemath:cosmo:invalid_input ricemath.cosmo.set_values_of('no_such_key')
%!error id=ricemath:cosmo:invalid_input ricemath.cosmo.set_params('no_such_key')
