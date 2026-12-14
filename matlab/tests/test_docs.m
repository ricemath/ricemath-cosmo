function test_docs()
    % TEST_DOCS  Check the documented script, output, and complete function list.
    % Copyright (c) 2026 Kevin J. Rice
    test('test_docs');
end

%!function compare_lines(actual, expected, label)
%!  a = strsplit(actual, '\n', 'collapsedelimiters', false);
%!  b = strsplit(expected, '\n', 'collapsedelimiters', false);
%!  for k = 1:max(numel(a), numel(b))
%!    assert(k <= numel(a) && k <= numel(b), '%s line %d: line count differs', label, k);
%!    assert(strcmp(a{k}, b{k}), '%s line %d: expected "%s", got "%s"', ...
%!           label, k, b{k}, a{k});
%!  end
%!endfunction

%!test
%! root = fullfile(fileparts(which('run_tests')), '..', '..');
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! script = fullfile(root, 'matlab', 'examples', 'example.m');
%! block = regexp(doc, '```matlab\n([\s\S]*?)```', 'tokens');
%! assert(!isempty(block), 'missing MATLAB example block');
%! compare_lines(fileread(script), block{end}{1}, 'example source');
%! expected = regexp(doc, ['<!-- expected output of matlab/examples/example.m -->\s*' ...
%!                        '```text\n([\s\S]*?)```'], 'tokens', 'once');
%! assert(!isempty(expected), 'missing expected output block');
%! actual = evalc('eval(fileread(script))');
%! compare_lines(actual, expected{1}, 'example output');
%! % A changed output line must be rejected with its line number.
%! bad = strrep(expected{1}, 'luminosity distance', 'changed distance');
%! try
%!   compare_lines(actual, bad, 'example output');
%!   error('mutation was accepted');
%! catch caught
%!   assert(!isempty(strfind(caught.message, 'example output line 1:')));
%! end
%! [status, listed] = system('python3 tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(listed), '\n');
%! bound = ricemath.cosmo.functions();
%! assert(sort(names(:)), sort(bound(:)));
%! for k = 1:numel(names)
%!   assert(!isempty(strfind(doc, ['`rm_cosmo_' names{k} '`'])), names{k});
%!   assert(!isempty(strfind(doc, ['ricemath.cosmo.' names{k} '('])), names{k});
%! end

%!test
%! % Every example block on the page runs and prints the text block that follows it.
%! root = fullfile(fileparts(which('run_tests')), '..', '..');
%! doc = fileread(fullfile(root, 'docs', 'matlab.md'));
%! pat = ['<!-- example -->\n```octave\n([\s\S]*?)```\n\n', ...
%!        '```text\n([\s\S]*?)```'];
%! pairs = regexp(doc, pat, 'tokens');
%! assert(numel(pairs) >= 36, 'too few example blocks: %d', numel(pairs));
%! for k = 1:numel(pairs)
%!   actual = evalc(pairs{k}{1});
%!   assert(strcmp(actual, pairs{k}{2}), 'page example %d: expected "%s", got "%s"', ...
%!          k, pairs{k}{2}, actual);
%! end
