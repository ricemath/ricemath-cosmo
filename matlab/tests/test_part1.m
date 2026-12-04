function test_part1()
    % TEST_PART1  Octave tests of the MEX gateway and the ricemath.cosmo wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    test('test_part1');
end

%!function c = model()
%!  c = struct('h0', 70, 'om0', 0.3, 'ode0', 0.7, 't_cmb0', 0, 'n_eff', 0, 'kind', 0);
%!endfunction

%!test
%! % Expected bits come from one run of the Rust library (fixture_results.tsv rows are
%! % checked by the gate; here the same C library is called through the wrapper).
%! c = model();
%! d = ricemath.cosmo.comoving_distance(c, 1);
%! assert(class(d), 'double');
%! assert(typecast(d, 'uint64'), typecast(rust_value('comoving_distance', 1), 'uint64'));
%! a = ricemath.cosmo.age(c, 0);
%! assert(typecast(a, 'uint64'), typecast(rust_value('age', 0), 'uint64'));
%! e = ricemath.cosmo.e_function(c, 1);
%! assert(typecast(e, 'uint64'), typecast(rust_value('e_function', 1), 'uint64'));

%!test
%! z = [0.1 0.5; 1 2; 3 4];
%! d = ricemath.cosmo.luminosity_distance(model(), z);
%! assert(size(d), size(z));
%! assert(d(2, 1), ricemath.cosmo.luminosity_distance(model(), 1));
%! s = ricemath.cosmo.luminosity_distance(model(), single(z));
%! assert(class(s), 'single');
%! m = ricemath.cosmo.model(model());
%! assert(m.h0, 70);
%! assert(m.flat, 1);

%!error <ricemath:cosmo:invalid_input> ricemath.cosmo.comoving_distance(struct('h0', -1), 1)
%!error <ricemath:cosmo:invalid_input> ricemath.cosmo.comoving_distance(struct('bogus', 1), 1)

%!test
%! try
%!   ricemath.cosmo.comoving_distance(struct('h0', -1, 'om0', 0.3, 'ode0', 0.7), 1);
%!   error('no error');
%! catch err
%!   assert(err.identifier, 'ricemath:cosmo:invalid_input');
%! end

%!test
%! text = fileread(fullfile(fileparts(which('run_tests')), '..', '..', 'Cargo.toml'));
%! tok = regexp(text, 'version\s*=\s*"([^"]+)"', 'tokens', 'once');
%! assert(ricemath.cosmo.version(), tok{1});

%!test
%! names = ricemath.cosmo.functions();
%! assert(numel(names) > 30);
%! for k = 1:numel(names)
%!   assert(exist(['ricemath.cosmo.' names{k}]) > 0 || ...
%!          exist(fullfile(fileparts(which('run_tests')), '..', 'generated', '+ricemath', ...
%!                         '+cosmo', [names{k} '.m']), 'file') == 2);
%! end

%!function v = rust_value(name, z)
%!  rows = load_results();
%!  v = rows.(name)(z);
%!endfunction
