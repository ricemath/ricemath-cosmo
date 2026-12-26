function test_part1()
    % TEST_PART1  Octave tests of the MEX gateway and the ricemath.cosmo wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    test('test_part1');
end

%!test
%! % Expected bits are the results of one Rust run (the fixture_results example, passed as a TSV
%! % file in RICEMATH_COSMO_RESULTS); three functions of three modules are replayed.
%! path = getenv('RICEMATH_COSMO_RESULTS');
%! assert(!isempty(path), 'RICEMATH_COSMO_RESULTS is not set');
%! one = @(h) typecast(fliplr(uint8(hex2dec(reshape(h, 2, [])'))'), 'double');
%! hexvec = @(t) cellfun(one, strsplit(t, ','));
%! lines = strsplit(fileread(path), "\n");
%! seen = struct('comoving_distance', 0, 'age', 0, 'e_function', 0);
%! for k = 1:numel(lines)
%!   col = strsplit(lines{k}, "\t");
%!   if numel(col) < 8 || !strcmp(col{1}, 'R') || !strcmp(col{2}, 'f64') || !strcmp(col{6}, '0')
%!     continue;
%!   end
%!   if !isfield(seen, col{3}) || seen.(col{3}) >= 5
%!     continue;
%!   end
%!   seen.(col{3}) += 1;
%!   v = hexvec(col{5});
%!   c = struct('kind', v(1), 'dark_energy', v(2), 'h0', v(3), 'om0', v(4), 'ode0', v(5), ...
%!             't_cmb0', v(6), 'n_eff', v(7), 'w0', v(8), 'wa', v(9));
%!   got = ricemath.cosmo.(col{3})(c, v(10));
%!   assert(sprintf('%016x', typecast(got, 'uint64')), col{7});
%! end
%! assert(seen.comoving_distance + seen.age + seen.e_function, 15);

%!test
%! mdl = struct('h0', 70, 'om0', 0.3, 'ode0', 0.7, 't_cmb0', 0, 'n_eff', 0, 'kind', 0);
%! z = [0.1 0.5; 1 2; 3 4];
%! d = ricemath.cosmo.luminosity_distance(mdl, z);
%! assert(size(d), size(z));
%! assert(d(2, 1), ricemath.cosmo.luminosity_distance(mdl, 1));
%! s = ricemath.cosmo.luminosity_distance(mdl, single(z));
%! assert(class(s), 'single');
%! m = ricemath.cosmo.model(mdl);
%! assert(m.h0, 70);
%! assert(m.flat, 1);

%!error id=ricemath:cosmo:invalid_input ricemath.cosmo.comoving_distance(struct('h0', -1), 1)
%!error id=ricemath:cosmo:invalid_input ricemath.cosmo.comoving_distance(struct('bogus', 1), 1)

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
