function test_errors()
    % TEST_ERRORS  Octave tests of the error forms: one error per kind that the fixtures hold.
    % Copyright (c) 2026 Kevin J. Rice
    test('test_errors');
end

%!function m = good_model()
%!  m = struct('h0', 70, 'om0', 0.3, 'ode0', 0.7, 't_cmb0', 0, 'n_eff', 0, 'kind', 0);
%!endfunction

%!test
%! % invalid_input at params: the one-output form throws with the Rust Display words.
%! m = good_model();
%! m.h0 = -1;
%! try
%!   ricemath.cosmo.comoving_distance(m, 1);
%!   error('no error');
%! catch e
%!   assert(e.identifier, 'ricemath:cosmo:invalid_input');
%!   assert(e.message, 'invalid input h0: must be finite and greater than 0');
%! end

%!test
%! % invalid_input at params: the two-output form does not throw and holds the detail.
%! m = good_model();
%! m.h0 = -1;
%! [r, err] = ricemath_cosmo_call('comoving_distance', m, 1);
%! assert(isempty(r));
%! assert(err.status, 257);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'h0');
%! assert(err.reason, 'must be finite and greater than 0');
%! assert(err.message, ['invalid input h0: ' err.reason]);

%!test
%! % invalid_input at the redshift: the position is the argument z.
%! [r, err] = ricemath_cosmo_call('comoving_distance', good_model(), NaN);
%! assert(isempty(r));
%! assert(err.status, 513);
%! assert(err.field, 'z');

%!test
%! % no_value: the distance modulus at z 0; no field and no position.
%! try
%!   ricemath.cosmo.distance_modulus(good_model(), 0);
%!   error('no error');
%! catch e
%!   assert(e.identifier, 'ricemath:cosmo:no_value');
%!   assert(strncmp(e.message, 'no value: ', 10));
%! end
%! [r, err] = ricemath_cosmo_call('distance_modulus', good_model(), 0);
%! assert(isempty(r));
%! assert(err.status, 2);
%! assert(err.kind_name, 'no_value');
%! assert(!isfield(err, 'field'));
%! assert(err.message, ['no value: ' err.reason]);

%!test
%! % success: the two-output form gives the value and an empty err.
%! [r, err] = ricemath_cosmo_call('comoving_distance', good_model(), 1);
%! assert(isempty(err));
%! assert(r, ricemath.cosmo.comoving_distance(good_model(), 1));

%!test
%! % a wrong call still throws in the two-output form: it is no C status.
%! try
%!   [r, err] = ricemath_cosmo_call('comoving_distance', good_model(), 'a');
%!   error('no error');
%! catch e
%!   assert(e.identifier, 'ricemath:cosmo:invalid_input');
%! end

%!test
%! % The second redshift keeps its core field and its distinct C argument position.
%! [r, err] = ricemath_cosmo_call('comoving_distance_between', good_model(), 1, 0);
%! assert(isempty(r));
%! assert(err.status, 769);
%! assert(err.field, 'z2');
%! assert(err.reason, 'must be at least z1');
%! try
%!   ricemath.cosmo.comoving_distance_between(good_model(), 1, 0);
%!   error('no error');
%! catch e
%!   assert(e.identifier, 'ricemath:cosmo:invalid_input');
%!   assert(e.message, err.message);
%! end
