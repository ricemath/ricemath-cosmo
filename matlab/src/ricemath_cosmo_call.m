function [out, err] = ricemath_cosmo_call(name, c, varargin)
    % RICEMATH_COSMO_CALL  Check the inputs and call the MEX gateway for one function.
    %   out = ricemath_cosmo_call(name, c, args...)
    %   [out, err] = ricemath_cosmo_call(name, c, args...)
    %
    % Inputs: name of the function, scalar struct c of model fields, real numeric arrays.
    % Outputs: array or struct; single when any input is single.
    %   err is [] on success, else a struct with status, kind_name, message, and field and
    %   reason when the detail holds them; out is [] then.
    % Errors: ricemath:cosmo:invalid_input and the C status kinds; with two outputs a C
    %   status does not throw, but a wrong call (bad type, bad shape) still does.
    % Copyright (c) 2026 Kevin J. Rice
    names = {'h0', 'om0', 'ode0', 't_cmb0', 'n_eff', 'w0', 'wa', 'kind', 'dark_energy'};
    check_model(c, names);
    params = zeros(1, numel(names));
    use_single = false;
    for k = 1:numel(names)
        if isfield(c, names{k})
            params(k) = scalar_value(c.(names{k}), names{k});
            use_single = use_single || isa(c.(names{k}), 'single');
        end
    end
    args = cell(size(varargin));
    for k = 1:numel(varargin)
        v = varargin{k};
        if isstruct(v)
            % The plain numeric path found a nonnumber: the gateway reads the struct.
            args{k} = v;
            continue
        end
        if ~(isnumeric(v) || islogical(v)) || ~isreal(v)
            error('ricemath:cosmo:invalid_input', 'argument %d must be a real array', k);
        end
        use_single = use_single || isa(v, 'single');
        args{k} = double(v);
    end
    err = [];
    try
        out = ricemath_cosmo_mex(name, double(use_single), params, args{:});
    catch caught
        err = status_error(caught);
        if isempty(err)
            rethrow(caught);
        end
        if nargout < 2
            error(['ricemath:cosmo:' err.kind_name], '%s', err.message);
        end
        out = [];
        return
    end
    if use_single
        if isstruct(out)
            out = structfun(@single, out, 'UniformOutput', false);
        else
            out = single(out);
        end
    end
end

function check_model(c, names)
    % Check the model shape and fields before building the C parameters.
    if ~isstruct(c) || ~isscalar(c)
        error('ricemath:cosmo:invalid_input', 'the model must be a scalar struct');
    end
    unknown = setdiff(fieldnames(c), names);
    if ~isempty(unknown)
        error('ricemath:cosmo:invalid_input', 'unknown model field %s', unknown{1});
    end
end

function err = status_error(caught)
    % Rebuild the C status and detail from the error of the gateway; [] when it is no C status.
    kinds = {'invalid_input', 'no_value', 'no_convergence', 'null_pointer', 'panic', ...
             'unknown_error'};
    tok = regexp(caught.identifier, '^ricemath:cosmo:(\w+)$', 'tokens', 'once');
    err = [];
    if isempty(tok) || ~any(strcmp(tok{1}, kinds))
        return
    end
    kind = find(strcmp(tok{1}, kinds));
    field = '';
    reason = regexprep(caught.message, '^ricemath_cosmo_mex: ', '');
    if kind == 1
        parts = regexp(reason, '^([a-z_0-9]+): (.*)$', 'tokens', 'once');
        if isempty(parts)
            return
        end
        field = parts{1};
        reason = parts{2};
    end
    words = strrep(tok{1}, '_', ' ');
    err = struct('status', kind + 256 * argument_position(field), 'kind_name', tok{1});
    if isempty(field)
        err.message = [words ': ' reason];
    else
        err.message = [words ' ' field ': ' reason];
        err.field = field;
    end
    err.reason = reason;
end

function p = argument_position(field)
    % One plus the zero-based C argument of the field; 0 when it has none.
    model_fields = {'kind', 'dark_energy', 'h0', 'om0', 'ode0', 't_cmb0', 'n_eff', 'w', ...
                    'w0', 'wa'};
    p = 0;
    if any(strcmp(field, model_fields))
        p = 1;
    elseif any(strcmp(field, {'z', 'z1', 'value'}))
        p = 2;
    elseif strcmp(field, 'z2')
        p = 3;
    end
end

function v = scalar_value(x, field)
    if ~(isnumeric(x) || islogical(x)) || ~isscalar(x) || ~isreal(x)
        error('ricemath:cosmo:invalid_input', 'model field %s must be a real scalar', field);
    end
    v = double(x);
end
