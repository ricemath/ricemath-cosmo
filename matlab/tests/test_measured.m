function test_measured()
    % TEST_MEASURED  Octave tests of scalar struct inputs {value, std_dev} through the MEX gateway.
    % Copyright (c) 2026 Kevin J. Rice
    test('test_measured');
end

%!function m = flat_model()
%!  m = struct('h0', 70, 'om0', 0.3, 'ode0', 0.7, 't_cmb0', 0, 'n_eff', 0, 'kind', 0);
%!endfunction

%!test
%! % Plain numbers keep the plain result: a number and a zero-deviation struct agree to the bit.
%! m = flat_model();
%! plain = ricemath_cosmo_call('comoving_distance', m, 1.5);
%! r = ricemath_cosmo_call('comoving_distance', m, struct('value', 1.5, 'std_dev', 0));
%! assert(isstruct(r));
%! assert(r.value == plain);
%! assert(r.std_dev, 0);
%! assert(numel(r.gradient), 1);
%! assert(isempty(r.unavailable));

%!test
%! % The deviation is the gradient times the input deviation for one independent input.
%! m = flat_model();
%! r = ricemath_cosmo_call('comoving_distance', m, struct('value', 1, 'std_dev', 0.01));
%! h = 1e-5;
%! d = (ricemath_cosmo_call('comoving_distance', m, 1 + h) ...
%!      - ricemath_cosmo_call('comoving_distance', m, 1 - h)) / (2 * h);
%! assert(r.gradient, d, 1e-6 * abs(d));
%! assert(r.std_dev, abs(d) * 0.01, 1e-6 * abs(d) * 0.01);

%!test
%! % Mixed numbers and structs in argument order; both deviations count, independently.
%! m = flat_model();
%! z2 = struct('value', 1, 'std_dev', 0.02);
%! r = ricemath_cosmo_call('comoving_distance_between', m, 0.5, z2);
%! a = ricemath_cosmo_call('comoving_distance_between', m, 0.5, struct('value', 1, 'std_dev', 0));
%! assert(r.value == a.value);
%! assert(r.gradient(1) != 0);
%! assert(r.std_dev, abs(r.gradient(2)) * 0.02, 1e-9);

%!test
%! % Errors: a struct array, a struct without std_dev, a negative or NaN deviation.
%! m = flat_model();
%! bad = {struct('value', {1, 2}, 'std_dev', {0, 0}), struct('value', 1), ...
%!        struct('value', 1, 'std_dev', -1), struct('value', 1, 'std_dev', NaN)};
%! ids = {'ricemath:cosmo:invalid_input', 'ricemath:cosmo:invalid_input', ...
%!        'ricemath:cosmo:bad_std_dev', 'ricemath:cosmo:bad_std_dev'};
%! for k = 1:numel(bad)
%!   try
%!     ricemath_cosmo_call('comoving_distance', m, bad{k});
%!     error('no error');
%!   catch e
%!     assert(e.identifier, ids{k});
%!   end
%! end

%!test
%! % An invalid nominal point keeps the original core reason.
%! m = flat_model();
%! try
%!   ricemath_cosmo_call('comoving_distance', m, struct('value', -1, 'std_dev', 0.1));
%!   error('no error');
%! catch e
%!   assert(e.identifier, 'ricemath:cosmo:invalid_input');
%!   assert(~isempty(strfind(e.message, 'z')));
%! end

%!test
%! % Linked inputs: a correlation matrix over the model fields and arguments uses full covariance.
%! m = flat_model();
%! z1 = struct('value', 0.5, 'std_dev', 0.02);
%! z2 = struct('value', 1, 'std_dev', 0.03);
%! ind = ricemath_cosmo_call('comoving_distance_between', m, z1, z2);
%! corr = eye(9);
%! corr(8, 9) = -0.7;
%! corr(9, 8) = -0.7;
%! linked = ricemath_cosmo_call('comoving_distance_between', m, z1, z2, corr);
%! g = ind.gradient .* [0.02, 0.03];
%! want = sqrt(g * [1 -0.7; -0.7 1] * g');
%! assert(linked.std_dev, want, 1e-9 * want);
%! assert(linked.std_dev != ind.std_dev);
%! assert(linked.value == ind.value);
%! try
%!   ricemath_cosmo_call('comoving_distance_between', m, z1, z2, eye(3));
%!   error('no error');
%! catch e
%!   assert(e.identifier, 'ricemath:cosmo:invalid_input');
%! end

%!test
%! % Range warning: the two-deviation interval leaves z >= 0; the result is still returned.
%! m = flat_model();
%! lastwarn('');
%! [r, ~] = ricemath_cosmo_call('comoving_distance', m, struct('value', 0.05, 'std_dev', 0.1));
%! [~, id] = lastwarn();
%! assert(id, 'ricemath:cosmo:near_limit');
%! assert(isfinite(r.value));
%! lastwarn('');
%! ricemath_cosmo_call('comoving_distance', m, struct('value', 1, 'std_dev', 0.001));
%! [~, id] = lastwarn();
%! assert(isempty(id));

%!test
%! % Reference agreement: nominal bits, gradient and std_dev of the redshift input.
%! % The gate runs the tests from the repository root.
%! lines = strsplit(fileread(fullfile(pwd, 'tests', 'data', 'uncertain_reference.tsv')), "\n");
%! checked = 0;
%! for k = 1:numel(lines)
%!   if isempty(lines{k}) || lines{k}(1) == '#'
%!     continue
%!   end
%!   f = strsplit(lines{k}, "\t");
%!   v = str2double(f(4:11));
%!   s = str2double(f(12:19));
%!   g = str2double(f(20:27));
%!   fn = f{3};
%!   if any(strcmp(fn, {'drag_redshift_eh98', 'recombination_redshift_hs96'}))
%!     continue
%!   end
%!   c = struct('h0', v(1), 'om0', v(2), 'ode0', v(3), 't_cmb0', v(4), 'n_eff', v(5), ...
%!              'kind', 1 - str2double(f{1}), 'dark_energy', 0);
%!   if strcmp(f{2}, 'constant')
%!     c.dark_energy = 1;
%!     c.w0 = v(6);
%!   elseif strcmp(f{2}, 'cpl')
%!     c.dark_energy = 2;
%!     c.w0 = v(6);
%!     c.wa = v(7);
%!   end
%!   try
%!     plain = ricemath_cosmo_call(fn, c, v(8));
%!   catch
%!     continue
%!   end
%!   r = ricemath_cosmo_call(fn, c, struct('value', v(8), 'std_dev', s(8)));
%!   assert(r.value == plain);
%!   tol = 1e-9 * abs(g(8)) + 1e-12 * abs(plain) + 1e-300;
%!   assert(r.gradient(1), g(8), tol);
%!   assert(r.std_dev, abs(g(8)) * s(8), 1e-9 * abs(g(8) * s(8)) + 1e-12 * abs(plain));
%!   checked = checked + 1;
%! end
%! assert(checked >= 50);
