function out = ricemath_cosmo_settings(op, varargin)
    % RICEMATH_COSMO_SETTINGS  The settings value of the cosmology library.
    %   s = ricemath_cosmo_settings('default')
    %   s = ricemath_cosmo_settings('from_file', path)
    %   s = ricemath_cosmo_settings('from_env' [, env])
    %   v = ricemath_cosmo_settings('get', s, key)
    %   s = ricemath_cosmo_settings('set', s, key, value [, std_dev])
    %   s = ricemath_cosmo_settings('set_named', s, key, name)
    %   s = ricemath_cosmo_settings('apply_yaml', s, text)
    %   s = ricemath_cosmo_settings('apply_env_text', s, text)
    %   s = ricemath_cosmo_settings('apply_env_var', s, name, value)
    %   t = ricemath_cosmo_settings('yaml', s)
    %   h = ricemath_cosmo_settings('fingerprint', s)
    %   d = ricemath_cosmo_settings('describe', s)
    %   s = ricemath_cosmo_settings('validate', s)
    %   c = ricemath_cosmo_settings('cosmology', s)   (checked model fields)
    %   r = ricemath_cosmo_settings('call', s, name, a1 [, a2])   (the settings forms)
    %
    % A settings value s is a struct with the field rm_settings (the bytes of the C record).
    % It is a value: an edit gives a new s. The order of the sources, last wins: defaults,
    % the file that RICEMATH_CONFIG names, the variables RICEMATH_COSMO_*, the program (an
    % edit), the settings argument of a function. No file is searched. from_env takes an
    % optional struct of variables (field names are the variable names) in place of the
    % process environment.
    % Outputs: a settings value, a number (get), text (yaml, fingerprint as 16 hex digits)
    %   or a struct array of the keys (describe).
    % Errors: ricemath:cosmo:invalid_input with the reason, the key and the line of the text.
    % Copyright (c) 2026 Kevin J. Rice
    switch op
        case 'default'
            out = struct('rm_settings', ricemath_cosmo_mex('settings', 'default'));
        case 'from_file'
            out = read_file(ricemath_cosmo_settings('default'), varargin{1});
        case 'from_env'
            out = from_env(varargin{:});
        case 'get'
            out = get_value(varargin{:});
        case 'describe'
            out = describe(varargin{1});
        case 'cosmology'
            check(varargin{1});
            out = ricemath_cosmo_mex('settings', 'cosmology', varargin{1}.rm_settings);
        case 'call'
            out = call(varargin{:});
        case 'yaml'
            out = ricemath_cosmo_mex('settings', 'yaml', varargin{1}.rm_settings);
        case 'fingerprint'
            out = ricemath_cosmo_mex('settings', 'fingerprint', varargin{1}.rm_settings);
        otherwise
            out = edit(op, varargin{:});
    end
end

function out = call(s, name, varargin)
    % Call a function with the settings: real arrays, a scalar is broadcast.
    check(s);
    args = cell(size(varargin));
    use_single = false;
    for k = 1:numel(varargin)
        if ~(isnumeric(varargin{k}) || islogical(varargin{k})) || ~isreal(varargin{k})
            error('ricemath:cosmo:invalid_input', 'argument %d must be a real array', k);
        end
        use_single = use_single || isa(varargin{k}, 'single');
        args{k} = double(varargin{k});
    end
    out = ricemath_cosmo_mex('settings', 'call', s.rm_settings, name, args{:});
    if use_single
        out = single(out);
    end
end

function out = edit(op, s, varargin)
    % Run one edit of the C record and give back the new settings value.
    check(s);
    block = ricemath_cosmo_mex('settings', op, s.rm_settings, varargin{:});
    out = struct('rm_settings', block);
end

function check(s)
    if ~isstruct(s) || ~isfield(s, 'rm_settings')
        error('ricemath:cosmo:invalid_input', 'settings: not a settings value');
    end
end

function s = read_file(s, path)
    % Read one .yml file, or a .env file when the name ends with .env.
    fid = fopen(path, 'r');
    if fid < 0
        error('ricemath:cosmo:invalid_input', 'settings: cannot read the file %s', path);
    end
    text = fread(fid, Inf, 'char=>char')';
    fclose(fid);
    [~, name, ext] = fileparts(path);
    if strcmp(ext, '.env') || strncmp([name ext], '.env', 4)
        s = edit('apply_env_text', s, text);
    else
        s = edit('apply_yaml', s, text);
    end
end

function s = from_env(env)
    % Defaults, then the RICEMATH_CONFIG file, then the RICEMATH_COSMO_* variables.
    if nargin < 1
        env = process_env();
    end
    s = ricemath_cosmo_settings('default');
    if isfield(env, 'RICEMATH_CONFIG') && ~isempty(env.RICEMATH_CONFIG)
        s = read_file(s, env.RICEMATH_CONFIG);
    end
    names = sort(fieldnames(env));
    for k = 1:numel(names)
        if strncmp(names{k}, 'RICEMATH_COSMO_', 15) && ~strcmp(names{k}, 'RICEMATH_COSMO_LIB')
            s = edit('apply_env_var', s, names{k}, env.(names{k}));
        end
    end
end

function env = process_env()
    % Octave and MATLAB cannot list the environment: ask for the name of each key.
    env = struct();
    path = getenv('RICEMATH_CONFIG');
    if ~isempty(path)
        env.RICEMATH_CONFIG = path;
    end
    count = ricemath_cosmo_mex('settings', 'info_count');
    for k = 0:count - 1
        info = ricemath_cosmo_mex('settings', 'info', k);
        name = ['RICEMATH_COSMO_' upper(strrep(info.key, '.', '_'))];
        value = getenv(name);
        if ~isempty(value)
            env.(name) = value;
        end
    end
end

function v = get_value(s, key)
    % A number, or the text of a key that selects (parameters, halo_reference, ...).
    check(s);
    selects = {'parameters', 'halo_reference', 'concentration_relation', ...
               'multiplicity_function'};
    if any(strcmp(key, selects))
        text = ricemath_cosmo_mex('settings', 'yaml', s.rm_settings);
        name = regexptranslate('escape', key);
        tok = regexp(text, ['(?m)^\s*' name ':[^\n]*\n\s*set:\s*(\S+)'], 'tokens', 'once');
        if isempty(tok)
            tok = regexp(text, ['(?m)^\s*' name ':\s*([^\s#]+)'], 'tokens', 'once');
        end
        if isempty(tok)
            error('ricemath:cosmo:invalid_input', '%s: not in the written text (key %s)', ...
                  key, key);
        end
        v = tok{1};
        return
    end
    v = ricemath_cosmo_mex('settings', 'get', s.rm_settings, key);
end

function d = describe(s)
    % One entry for each key: value, std_dev, unit, citation, locator, text.
    check(s);
    count = ricemath_cosmo_mex('settings', 'info_count');
    d = struct('key', {}, 'value', {}, 'std_dev', {}, 'unit', {}, 'citation', {}, ...
               'locator', {}, 'text', {});
    for k = 0:count - 1
        info = ricemath_cosmo_mex('settings', 'info', k);
        if numel(info.key) > 3 && strcmp(info.key(end - 2:end), '_sd')
            continue
        end
        try
            value = get_value(s, info.key);
        catch
            value = [];
        end
        try
            sd = get_value(s, [info.key '_sd']);
        catch
            sd = [];
        end
        d(end + 1) = struct('key', info.key, 'value', value, 'std_dev', sd, ...
                            'unit', info.unit, 'citation', info.citation, ...
                            'locator', info.locator, 'text', info.text); %#ok<AGROW>
    end
end
