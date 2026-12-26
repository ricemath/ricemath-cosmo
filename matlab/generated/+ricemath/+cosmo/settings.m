function out = settings(op, varargin)
    % SETTINGS  The settings value: default, from_file, from_env, get, set, set_named,
    %   apply_yaml, apply_env_text, apply_env_var, yaml, fingerprint, describe, validate.
    %   s = ricemath.cosmo.settings('default')
    %   See ricemath_cosmo_settings for each form. Give s as the first argument of a
    %   function that has a settings form (for example age) to use it.
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cosmo_settings(op, varargin{:});
end
