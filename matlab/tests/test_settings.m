function test_settings()
    % TEST_SETTINGS  Octave tests of the settings: config cases, order of sources, argument.
    % Copyright (c) 2026 Kevin J. Rice
    test('test_settings');
end

%!function s = yaml_text()
%!  s = sprintf(['cosmo:\n  parameters: planck2018_ttteee_lowe_lensing_bao\n', ...
%!               '  parameters.h0: 70\n  parameters.h0_sd: 1.2\n', ...
%!               '  include_radiation: 0\n  halo_reference: ''mean''\n']);
%!endfunction

%!function path = write_temp(text, ext)
%!  path = [tempname() ext];
%!  fid = fopen(path, 'w');
%!  fwrite(fid, text);
%!  fclose(fid);
%!endfunction

%!test
%! % The defaults carry the cited values and validate.
%! s = ricemath.cosmo.settings('default');
%! g = @(k) ricemath.cosmo.settings('get', s, k);
%! assert([g('parameters.h0') g('parameters.h0_sd') g('w0') g('halo_overdensity')], ...
%!        [67.36 0.54 -1 200]);
%! assert(ricemath.cosmo.settings('get', s, 'parameters'), 'planck2018_ttteee_lowe_lensing');
%! ricemath.cosmo.settings('validate', s);
%! d = ricemath.cosmo.settings('describe', s);
%! assert(any(strcmp({d.key}, 'parameters.h0')));

%!test
%! % The yaml forms, the line and the key of an error, and a failed apply changes nothing.
%! s = ricemath.cosmo.settings('apply_yaml', ricemath.cosmo.settings('default'), yaml_text());
%! g = @(k) ricemath.cosmo.settings('get', s, k);
%! assert([g('parameters.h0') g('parameters.h0_sd') g('parameters.om0')], [70 1.2 0.3111]);
%! assert(g('halo_reference'), 'mean');
%! before = ricemath.cosmo.settings('fingerprint', s);
%! try
%!   ricemath.cosmo.settings('apply_yaml', s, sprintf('cosmo:\n  halo_overdensti: 5\n'));
%!   error('no error');
%! catch e
%!   assert(e.identifier, 'ricemath:cosmo:invalid_input');
%!   assert(~isempty(strfind(e.message, 'key halo_overdensti, line 2')));
%! end
%! assert(ricemath.cosmo.settings('fingerprint', s), before);
%! t = ricemath.cosmo.settings('apply_yaml', ricemath.cosmo.settings('default'), ...
%!                             ricemath.cosmo.settings('yaml', s));
%! assert(ricemath.cosmo.settings('fingerprint', t), before);
%! u = ricemath.cosmo.settings('apply_yaml', ricemath.cosmo.settings('default'), '');
%! assert(ricemath.cosmo.settings('fingerprint', u), ...
%!        ricemath.cosmo.settings('fingerprint', ricemath.cosmo.settings('default')));

%!test
%! % Env text, one variable, a file, set_named and an unknown key.
%! s = ricemath.cosmo.settings('default');
%! s = ricemath.cosmo.settings('apply_env_text', s, sprintf('RICEMATH_COSMO_W0=-0.9\nOTHER=1\n'));
%! assert(ricemath.cosmo.settings('get', s, 'w0'), -0.9);
%! s = ricemath.cosmo.settings('apply_env_var', s, 'RICEMATH_COSMO_HALO_OVERDENSITY', '500');
%! assert(ricemath.cosmo.settings('get', s, 'halo_overdensity'), 500);
%! f = write_temp(yaml_text(), '.yml');
%! g = ricemath.cosmo.settings('from_file', f);
%! delete(f);
%! assert(ricemath.cosmo.settings('get', g, 'parameters.h0'), 70);
%! s = ricemath.cosmo.settings('set_named', s, 'parameters', 'planck2018_ttteee_lowe_lensing_bao');
%! assert(ricemath.cosmo.settings('get', s, 'parameters'), 'planck2018_ttteee_lowe_lensing_bao');
%! fail_id = '';
%! try
%!   ricemath.cosmo.settings('set', s, 'no_such_key', 1);
%! catch e
%!   fail_id = e.identifier;
%! end
%! assert(fail_id, 'ricemath:cosmo:invalid_input');

%!test
%! % The order of the sources: file, variables, program, argument.
%! f = write_temp(sprintf('cosmo:\n  w0: -0.9\n  wa: 0.1\n'), '.yml');
%! w = @(s) [ricemath.cosmo.settings('get', s, 'w0') ricemath.cosmo.settings('get', s, 'wa') ...
%!           ricemath.cosmo.settings('get', s, 'halo_overdensity')];
%! assert(w(ricemath.cosmo.settings('from_env', struct())), [-1 0 200]);
%! assert(w(ricemath.cosmo.settings('from_env', struct('RICEMATH_CONFIG', f))), [-0.9 0.1 200]);
%! both = ricemath.cosmo.settings('from_env', struct('RICEMATH_CONFIG', f, ...
%!                                                   'RICEMATH_COSMO_W0', '-0.8'));
%! delete(f);
%! assert(w(both), [-0.8 0.1 200]);
%! both = ricemath.cosmo.settings('set', both, 'w0', -0.7);
%! assert(ricemath.cosmo.settings('get', both, 'w0'), -0.7);
%! missing = [tempname() '.yml'];
%! fail_id = '';
%! try
%!   ricemath.cosmo.settings('from_env', struct('RICEMATH_CONFIG', missing));
%! catch e
%!   fail_id = e.identifier;
%! end
%! assert(fail_id, 'ricemath:cosmo:invalid_input');

%!test
%! % A function with a settings argument gives the result of the model call; a changed
%! % setting changes the result; a call without settings keeps its value.
%! s = ricemath.cosmo.settings('default');
%! s = ricemath.cosmo.settings('set', s, 'parameters.h0', 70);
%! s = ricemath.cosmo.settings('set', s, 'parameters.om0', 0.3);
%! s = ricemath.cosmo.settings('set', s, 'include_radiation', 0);
%! m = struct('h0', 70, 'om0', 0.3, 'kind', 0);
%! assert(ricemath.cosmo.comoving_distance(s, 1), ricemath.cosmo.comoving_distance(m, 1), 1e-9);
%! assert(ricemath.cosmo.age(s, [0.5 1]), ricemath.cosmo.age(m, [0.5 1]), 1e-9);
%! w = ricemath.cosmo.settings('set', s, 'w0', -0.6);
%! assert(ricemath.cosmo.comoving_distance(w, 1) ~= ricemath.cosmo.comoving_distance(s, 1));
%! try
%!   ricemath.cosmo.comoving_distance(s, -1);
%!   error('no error');
%! catch e
%!   assert(e.identifier, 'ricemath:cosmo:invalid_input');
%! end

%!test
%! % Given generated halo rows, the converted settings preserve the model and oracle result.
%! data = fullfile(fileparts(which('run_tests')), '..', '..', 'tests', 'data', 'halo.tsv');
%! rows = textscan(fileread(data), repmat('%s', 1, 10), 'Delimiter', "\t", ...
%!                 'CommentStyle', '#', 'Whitespace', '');
%! seen = 0;
%! for k = 2:numel(rows{1})
%!   if ~strcmp(rows{1}{k}, 'virial_overdensity_bn98') || ~strcmp(rows{2}{k}, 'f64')
%!     continue
%!   end
%!   v = cellfun(@(col) str2double(col{k}), rows(4:end));
%!   s = ricemath.cosmo.settings('default');
%!   s = ricemath.cosmo.settings('set', s, 'parameters.h0', v(1));
%!   s = ricemath.cosmo.settings('set', s, 'parameters.om0', v(2));
%!   s = ricemath.cosmo.settings('set', s, 'include_radiation', 0);
%!   c = ricemath.cosmo.settings('cosmology', s);
%!   assert([c.h0 c.om0 c.kind c.t_cmb0 c.n_eff c.dark_energy], [v(1) v(2) 0 0 0 0]);
%!   got = ricemath.cosmo.virial_overdensity_bn98(c, v(3));
%!   assert(abs(got - v(6)) <= v(7) * eps * abs(v(6)));
%!   seen = seen + 1;
%! end
%! assert(seen > 0);

%!test
%! % Radiation, both dark-energy variants, malformed settings and C errors are preserved.
%! s = ricemath.cosmo.settings('default');
%! c = ricemath.cosmo.settings('cosmology', s);
%! assert(c.t_cmb0, ricemath.cosmo.settings('get', s, 'parameters.t_cmb0'));
%! assert(c.n_eff, ricemath.cosmo.settings('get', s, 'parameters.n_eff'));
%! s = ricemath.cosmo.settings('set', s, 'w0', -0.9);
%! c = ricemath.cosmo.settings('cosmology', s);
%! assert([c.dark_energy c.w0], [1 -0.9]);
%! s = ricemath.cosmo.settings('set', s, 'wa', 0.1);
%! c = ricemath.cosmo.settings('cosmology', s);
%! assert([c.dark_energy c.w0 c.wa], [2 -0.9 0.1]);
%! s = ricemath.cosmo.settings('set_named', s, 'parameters', 'wmap9_ecmb_bao_h0');
%! caught = false;
%! try
%!   ricemath.cosmo.settings('cosmology', s);
%! catch e
%!   assert(e.identifier, 'ricemath:cosmo:no_value');
%!   caught = true;
%! end
%! assert(caught);
%! caught = false;
%! try
%!   ricemath.cosmo.settings('cosmology', struct());
%! catch e
%!   assert(e.identifier, 'ricemath:cosmo:invalid_input');
%!   caught = true;
%! end
%! assert(caught);
