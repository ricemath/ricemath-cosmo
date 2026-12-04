function test_replay()
    % TEST_REPLAY  Octave replay of every fixture row against the results of the Rust core.
    % Copyright (c) 2026 Kevin J. Rice
    test('test_replay');
end

%!function path = results_path()
%!  path = getenv('RICEMATH_COSMO_RESULTS');
%!  if isempty(path)
%!    error('RICEMATH_COSMO_RESULTS is not set: set it to the fixture_results.tsv file');
%!  end
%!endfunction

%!function d = hex_doubles(text)
%! % One double per comma-separated 16-digit hex word (the bits of the Rust value).
%!  d = hex2num(char(strsplit(text, ',')))';
%!endfunction

%!function b = bits(x)
%!  b = typecast(double(x(:))', 'uint64');
%!endfunction

%!function c = model_of(v)
%!  c = struct('kind', v(1), 'dark_energy', v(2), 'h0', v(3), 'om0', v(4), 'ode0', v(5), ...
%!             't_cmb0', v(6), 'n_eff', v(7), 'w0', v(8), 'wa', v(9));
%!endfunction

%!function [result, caught] = run_wrapper(col, v)
%! % The public wrapper with the model of the row; caught is the error or [].
%!  args = num2cell(v(10:end));
%!  c = model_of(v);
%!  if strcmp(col{2}, 'f32')
%!    c = structfun(@single, c, 'UniformOutput', false);
%!    args = cellfun(@single, args, 'UniformOutput', false);
%!  end
%!  result = [];
%!  caught = [];
%!  try
%!    result = ricemath.cosmo.(col{3})(c, args{:});
%!  catch caught
%!  end
%!endfunction

%!function why = compare_row(col)
%! % Empty when the row replays equal; else the first difference as text.
%!  v = hex_doubles(col{5});
%!  want_status = str2double(col{6});
%!  [result, caught] = run_wrapper(col, v);
%!  why = '';
%!  if want_status ~= 0
%!    why = compare_error(col, v, caught, want_status);
%!    return;
%!  end
%!  if ~isempty(caught)
%!    why = ['threw ' caught.identifier ': ' caught.message];
%!    return;
%!  end
%!  if isstruct(result)
%!    result = cellfun(@double, struct2cell(result))';
%!  end
%!  want = hex_doubles(col{7});
%!  if ~isequal(bits(result), bits(want))
%!    why = sprintf('bits %s, want %s', sprintf('%016x', bits(result)), col{7});
%!  end
%!endfunction

%!function why = compare_error(col, v, caught, want_status)
%! % Status and detail field of a failing row: the wrapper must throw, the call helper decodes.
%!  why = '';
%!  if isempty(caught)
%!    why = sprintf('no error, want status %d', want_status);
%!    return;
%!  end
%!  args = num2cell(v(10:end));
%!  c = model_of(v);
%!  if strcmp(col{2}, 'f32')
%!    c = structfun(@single, c, 'UniformOutput', false);
%!    args = cellfun(@single, args, 'UniformOutput', false);
%!  end
%!  [r, err] = ricemath_cosmo_call(col{3}, c, args{:});
%!  if isempty(err) || ~isempty(r)
%!    why = 'two-output form did not give an error';
%!  % The producer reports a core kind; C additionally encodes the argument position.
%!  elseif mod(err.status, 256) ~= want_status
%!    why = sprintf('status %d, want %d', err.status, want_status);
%!  elseif ~strcmp(caught.identifier, ['ricemath:cosmo:' err.kind_name])
%!    why = ['identifier ' caught.identifier];
%!  elseif strcmp(col{8}, '-') && isfield(err, 'field')
%!    why = ['field ' err.field ', want none'];
%!  elseif ~strcmp(col{8}, '-') && ~(isfield(err, 'field') && strcmp(err.field, col{8}))
%!    why = ['field differs, want ' col{8}];
%!  end
%!endfunction

%!function stats = replay(path)
%! % Replay every R line; stats holds the counts, the END count and the first differences.
%!  lines = strsplit(fileread(path), "\n");
%!  stats = struct('count', 0, 'errors', 0, 'end', -1, 'diffs', {{}}, 'seen', {{}});
%!  for k = 1:numel(lines)
%!    if strncmp(lines{k}, 'END ', 4)
%!      stats.end = str2double(lines{k}(5:end));
%!    elseif strncmp(lines{k}, "R\t", 2)
%!      col = strsplit(lines{k}, "\t");
%!      assert(numel(col) == 8, 'malformed R line %d', k);
%!      why = compare_row(col);
%!      stats.count += 1;
%!      stats.errors += str2double(col{6}) ~= 0;
%!      stats.seen{end + 1} = col{3};
%!      if ~isempty(why)
%!        stats.diffs{end + 1} = sprintf('line %d (%s %s %s): %s', k, col{3}, col{2}, col{4}, why);
%!      end
%!    end
%!  end
%!endfunction

%!test
%! tic;
%! stats = replay(results_path());
%! printf('replayed %d R lines (%d error rows), END %d, %d differences, %.1f s\n', ...
%!        stats.count, stats.errors, stats.end, numel(stats.diffs), toc);
%! printf('  %s\n', stats.diffs{1:min(10, numel(stats.diffs))});
%! assert(numel(stats.diffs), 0);
%! assert(stats.count, stats.end);
%! assert(stats.count > 0);
%! assert(numel(unique(stats.seen)), 32);
%! missing = sort(setdiff(ricemath.cosmo.functions(), stats.seen));
%! assert(missing, sort({'growth_factor', 'growth_rate', 'particle_horizon', ...
%!                       'sound_horizon', 'comoving_volume_between'}));

%!test
%! % Unset variable: the replay fails and the message names it.
%! old = getenv('RICEMATH_COSMO_RESULTS');
%! setenv('RICEMATH_COSMO_RESULTS', '');
%! try
%!   results_path();
%!   setenv('RICEMATH_COSMO_RESULTS', old);
%!   error('no error');
%! catch e
%!   setenv('RICEMATH_COSMO_RESULTS', old);
%!   assert(!isempty(strfind(e.message, 'RICEMATH_COSMO_RESULTS')));
%!   assert(isempty(strfind(e.message, 'no error')));
%! end

%!test
%! % A "-" detail field means none; a model error preserves the core field and kind.
%! v = [0, 0, 70, 0.3, 0.7, 0, 0, 0, 0, 0];
%! encoded = @(v) strjoin(cellstr(num2hex(v)), ',');
%! col = {'R', 'f64', 'distance_modulus', 'synthetic', encoded(v), '2', '-', '-'};
%! assert(compare_row(col), '');
%! col{8} = 'h0';
%! assert(!isempty(compare_row(col)));
%! v(3) = -1;
%! col = {'R', 'f64', 'comoving_distance', 'synthetic', encoded(v), '1', '-', 'h0'};
%! assert(compare_row(col), '');
%! col{6} = '2';
%! assert(!isempty(compare_row(col)));
