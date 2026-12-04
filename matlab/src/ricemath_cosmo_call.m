function out = ricemath_cosmo_call(name, c, varargin)
    % RICEMATH_COSMO_CALL  Check the inputs and call the MEX gateway for one function.
    %   out = ricemath_cosmo_call(name, c, args...)
    %
    % Inputs: name of the function, scalar struct c of model fields, real numeric arrays.
    % Outputs: array or struct; single when any input is single.
    % Errors: ricemath:cosmo:invalid_input and the C status kinds.
    % Copyright (c) 2026 Kevin J. Rice
    names = {'h0', 'om0', 'ode0', 't_cmb0', 'n_eff', 'w0', 'wa', 'kind', 'dark_energy'};
    if ~isstruct(c) || ~isscalar(c)
        error('ricemath:cosmo:invalid_input', 'the model must be a scalar struct');
    end
    unknown = setdiff(fieldnames(c), names);
    if ~isempty(unknown)
        error('ricemath:cosmo:invalid_input', 'unknown model field %s', unknown{1});
    end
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
        if ~(isnumeric(v) || islogical(v)) || ~isreal(v)
            error('ricemath:cosmo:invalid_input', 'argument %d must be a real array', k);
        end
        use_single = use_single || isa(v, 'single');
        args{k} = double(v);
    end
    out = ricemath_cosmo_mex(name, double(use_single), params, args{:});
    if use_single
        if isstruct(out)
            out = structfun(@single, out, 'UniformOutput', false);
        else
            out = single(out);
        end
    end
end

function v = scalar_value(x, field)
    if ~(isnumeric(x) || islogical(x)) || ~isscalar(x) || ~isreal(x)
        error('ricemath:cosmo:invalid_input', 'model field %s must be a real scalar', field);
    end
    v = double(x);
end
