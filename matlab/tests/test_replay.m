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
%!  elseif ~strcmp(caught.message, err.message)
%!    why = 'one-output and two-output messages differ';
%!  elseif ~strcmp(caught.identifier, ['ricemath:cosmo:' err.kind_name])
%!    why = ['identifier ' caught.identifier];
%!  elseif strcmp(col{8}, '-') && isfield(err, 'field')
%!    why = ['field ' err.field ', want none'];
%!  elseif ~strcmp(col{8}, '-') && ~(isfield(err, 'field') && strcmp(err.field, col{8}))
%!    why = ['field differs, want ' col{8}];
%!  end
%!endfunction

%!function stats = replay(path)
%! % Scan every row and sample each precision/function/status/field, plus every hundredth row.
%! % The gate also runs the complete Rust, C and wasm fixture replays.
%!  text = fileread(path);
%!  [last, ~, token] = regexp(text, 'END ([0-9]+)\s*$', 'start', 'end', 'tokens');
%!  assert(isscalar(last), 'missing or malformed END');
%!  data = textscan(text(1:last - 1), repmat('%s', 1, 8), ...
%!                  'Delimiter', "\t", 'Whitespace', '');
%!  count = numel(data{1});
%!  assert(all(cellfun(@numel, data) == count), 'malformed R columns');
%!  assert(all(strcmp(data{1}, 'R')), 'malformed R tag');
%!  assert(all(ismember(data{6}, {'0', '1', '2', '3'})), 'malformed core status');
%!  assert(all(ismember(data{2}, {'f64', 'f32'})), 'malformed precision');
%!  keys = strcat(data{2}, ':', data{3}, ':', data{6}, ':', data{8});
%!  [~, first] = unique(keys);
%!  selected = unique([first; (1:100:count)'; count]);
%!  stats = struct('count', count, 'errors', sum(~strcmp(data{6}, '0')), ...
%!                 'end', str2double(token{1}{1}), 'diffs', {{}}, ...
%!                 'seen', {unique(data{3})'}, 'replayed', numel(selected));
%!  for k = selected'
%!    col = cellfun(@(c) c{k}, data, 'UniformOutput', false);
%!    why = compare_row(col);
%!    if ~isempty(why)
%!      stats.diffs{end + 1} = sprintf('line %d (%s %s %s): %s', k, col{3}, col{2}, col{4}, why);
%!    end
%!  end
%!endfunction

%!test
%! tic;
%! stats = replay(results_path());
%! printf('scanned %d R lines (%d errors), replayed %d, END %d, %d differences, %.1f s\n', ...
%!        stats.count, stats.errors, stats.replayed, stats.end, numel(stats.diffs), toc);
%! printf('  %s\n', stats.diffs{1:min(10, numel(stats.diffs))});
%! assert(numel(stats.diffs), 0);
%! assert(stats.count, stats.end);
%! assert(stats.count > 0);
%! assert(numel(unique(stats.seen)), 32);
%! covered = union(stats.seen, structure_reference_replay());
%! missing = sort(setdiff(ricemath.cosmo.functions(), covered));
%! % Functions covered by test_halo_sets.m or separate module tests (not fixture_results.tsv).
%! other_tests = {'growth_factor', 'growth_rate', 'particle_horizon', ...
%!                'sound_horizon', 'comoving_volume_between', ...
%!                'proper_kpc_per_arcsec', 'lookback_time_between', ...
%!                'survey_comoving_volume', 'luminosity_erg_s', 'flux_erg_s_cm2', ...
%!                'band_luminosity_erg_s', 'virial_overdensity_bn98', ...
%!                'halo_radius_kpc', 'halo_mass_msun', 'nfw_density_msun_kpc3', ...
%!                'nfw_enclosed_mass_msun', 'nfw_circular_velocity_km_s', ...
%!                'nfw_potential_km2_s2', 'nfw_convert_concentration', ...
%!                'halo_concentration', 'halo_multiplicity', ...
%!                'set_count', 'set_key', 'set_values_of', 'set_params'};
%! assert(missing, sort(other_tests));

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
