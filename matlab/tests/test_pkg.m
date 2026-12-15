function test_pkg()
    % TEST_PKG  Build, install, and exercise an isolated Octave package.
    % Copyright (c) 2026 Kevin J. Rice
    test('test_pkg');
end

%!function restore_package(folder, old_path, prefix, archprefix, list)
%!  unwind_protect
%!    pkg('unload', 'ricemath-cosmo');
%!    pkg('uninstall', '-local', 'ricemath-cosmo');
%!  unwind_protect_cleanup
%!    path(old_path);
%!    pkg('prefix', prefix, archprefix);
%!    try
%!      pkg('local_list', list);
%!    catch caught
%!      % Octave sets the old location before trying to create a missing list file.
%!      assert(strcmp(pkg('local_list'), list) && !exist(list, 'file'), caught.message);
%!    end
%!    if exist(folder, 'dir')
%!      rmdir(folder, 's');
%!    end
%!  end_unwind_protect
%!endfunction

%!test
%! root = canonicalize_file_name(fullfile(fileparts(which('run_tests')), '..'));
%! entries = strsplit(path(), pathsep());
%! for k = 1:numel(entries)
%!   entries{k} = make_absolute_filename(entries{k});
%! end
%! original_path = path();
%! path(strjoin(entries, pathsep()));
%! old_path = original_path;
%! [prefix, archprefix] = pkg('prefix');
%! list = pkg('local_list');
%! % Resolve symlinks only when the package-list directory exists.
%! [list_dir, list_name, list_ext] = fileparts(list);
%! resolved_dir = canonicalize_file_name(list_dir);
%! if !isempty(resolved_dir)
%!   list = fullfile(resolved_dir, [list_name list_ext]);
%! end
%! folder = tempname();
%! mkdir(folder);
%! pkg('prefix', fullfile(folder, 'install'), fullfile(folder, 'arch'));
%! pkg('local_list', fullfile(folder, 'packages'));
%! cleanup = onCleanup(@() restore_package(folder, old_path, prefix, archprefix, list));
%! addpath(fullfile(root, 'pkg'));
%! mex_file = which('ricemath_cosmo_mex');
%! archive = build_pkg(fullfile(folder, 'build'), mex_file);
%! assert(exist(archive, 'file'), 2);
%! pkg('install', '-local', archive);
%! rmpath(fullfile(root, 'src'), fullfile(root, 'generated'), fileparts(mex_file));
%! clear ricemath_cosmo_mex ricemath_cosmo_call;
%! pkg('load', 'ricemath-cosmo');
%! assert(strncmp(which('ricemath_cosmo_mex'), folder, numel(folder)));
%! assert(strncmp(which('ricemath_cosmo_call'), folder, numel(folder)));
%! c = struct('h0', 70, 'om0', 0.3);
%! assert(ricemath.cosmo.e_function(c, 0), 1);
%! assert(ricemath.cosmo.e_function(c, single(0)), single(1));
%! desc = fileread(fullfile(root, 'pkg', 'DESCRIPTION'));
%! assert(!isempty(strfind(desc, ['Version: ' ricemath.cosmo.version()])));
%! files = untar(archive, fullfile(folder, 'inspect'));
%! assert(any(!cellfun('isempty', strfind(files, 'LICENSE-MIT'))));
%! assert(any(!cellfun('isempty', strfind(files, 'LICENSE-APACHE'))));
%! % Output in the checkout must fail before creating a directory.
%! rejected = fullfile(root, 'pkg', 'must_not_exist');
%! try
%!   build_pkg(rejected, mex_file);
%!   error('unsafe output accepted');
%! catch caught
%!   assert(caught.identifier, 'ricemath:cosmo:package_path');
%! end
%! assert(exist(rejected, 'dir'), 0);
%! clear cleanup;
%! assert(exist(folder, 'dir'), 0);
%! assert(path(), old_path);
%! assert(pkg('local_list'), list);
