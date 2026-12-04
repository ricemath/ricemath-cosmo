function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG  Stage and archive an Octave package outside the checkout.
    %   archive = build_pkg(out_dir, mex_file)
    %
    % Inputs: output directory outside the checkout and a compiled Octave MEX file.
    % Outputs: absolute path of ricemath-cosmo-<version>.tar.gz, for this platform.
    % Errors: ricemath:cosmo:package_path for an output path inside the checkout.
    % Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    root = canonicalize_file_name(fullfile(here, '..', '..'));
    out_dir = external_directory(out_dir, root);
    mex_file = canonicalize_file_name(mex_file);
    assert(~isempty(mex_file), 'the compiled MEX file must exist');
    description = fileread(fullfile(here, 'DESCRIPTION'));
    version = regexp(description, 'Version: ([^\s]+)', 'tokens', 'once');
    package = ['ricemath-cosmo-' version{1}];
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    top = fullfile(stage, package);
    inst = fullfile(top, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab', 'src', '*'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), inst);
    copyfile(mex_file, fullfile(inst, ['ricemath_cosmo_mex.' mexext()]));
    copyfile(fullfile(here, 'DESCRIPTION'), top);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(top, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), top);
    copyfile(fullfile(root, 'LICENSE-APACHE'), top);
    % The gateway function list is the generated --list inventory, without a Python dependency.
    names = ricemath.cosmo.functions();
    index = fopen(fullfile(top, 'INDEX'), 'w');
    assert(index >= 0, 'cannot write package INDEX');
    close_index = onCleanup(@() fclose(index));
    fprintf(index, 'ricemath-cosmo >> FLRW cosmology\nCosmology\n');
    for k = 1:numel(names)
        fprintf(index, ' ricemath.cosmo.%s\n', names{k});
    end
    fprintf(index, ' ricemath.cosmo.functions\n ricemath.cosmo.version\n');
    clear close_index;
    archive = fullfile(out_dir, [package '.tar.gz']);
    tar(archive, {package}, stage);
end

function out = external_directory(requested, root)
    % Resolve existing ancestors first, including symlinks, before making any output.
    out = make_absolute_filename(requested);
    ancestor = out;
    tail = '';
    while ~exist(ancestor, 'dir')
        [parent, leaf, ext] = fileparts(ancestor);
        assert(~strcmp(parent, ancestor), 'no existing output ancestor');
        tail = fullfile([leaf ext], tail);
        ancestor = parent;
    end
    resolved = canonicalize_file_name(ancestor);
    out = fullfile(resolved, tail);
    if strcmp(out, root) || strncmp(out, [root filesep()], numel(root) + 1)
        error('ricemath:cosmo:package_path', 'package output must be outside the checkout');
    end
    if ~exist(out, 'dir')
        [ok, message] = mkdir(out);
        assert(ok, message);
    end
end
