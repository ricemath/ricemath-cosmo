function seen = structure_reference_replay()
    % STRUCTURE_REFERENCE_REPLAY  Check structure wrappers against independent reference tables.
    %   seen = structure_reference_replay()
    % Outputs: names of functions whose reference rows and invalid input were checked.
    % Copyright (c) 2026 Kevin J. Rice
    data = fullfile(fileparts(mfilename('fullpath')), '..', '..', 'tests', 'data');
    seen = {};
    rows = reference_rows(fullfile(data, 'power_spectrum.tsv'), 10);
    for k = 1:numel(rows{1})
        v = cellfun(@(col) str2double(col{k}), rows(2:end));
        c = struct('h0', 100 * v(3), 'om0', v(1), 'kind', 0);
        if strcmp(rows{1}{k}, 'power')
            name = 'power_spectrum_eh98';
            % The power rows use this amplitude, as stated in the oracle generator.
            args = {v(6), v(7), v(5), 2.5e4, v(2), v(4)};
        elseif strcmp(rows{1}{k}, 'sigma8')
            name = 'sigma8_from_amplitude';
            args = {v(5), v(6), v(2), v(4)};
        else
            assert(strcmp(rows{1}{k}, 'amplitude'));
            name = 'amplitude_from_sigma8';
            args = {v(5), v(6), v(2), v(4)};
        end
        got = ricemath.cosmo.(name)(c, args{:});
        assert(abs(got - v(8)) <= v(9) * abs(v(8)));
        args{1} = NaN;
        check_invalid(name, c, args);
        seen = union(seen, {name});
    end
    rows = reference_rows(fullfile(data, 'transfer_eh98.tsv'), 8);
    for k = 1:numel(rows{1})
        name = rows{1}{k};
        v = cellfun(@(col) str2double(col{k}), rows(2:end));
        args = {v(5), v(1), v(2), v(3), v(4)};
        got = ricemath.cosmo.(name)(struct(), args{:});
        assert(abs(got - v(6)) <= v(7) * (abs(v(6)) + 1e-3));
        args{1} = -1;
        check_invalid(name, struct(), args);
        seen = union(seen, {name});
    end
    rows = reference_rows(fullfile(data, 'recombination.tsv'), 7);
    for k = 1:numel(rows{1})
        name = rows{1}{k};
        v = cellfun(@(col) str2double(col{k}), rows(3:end));
        args = {v(1), v(2)};
        precision = rows{2}{k};
        if strcmp(precision, 'f32')
            args = cellfun(@single, args, 'UniformOutput', false);
            epsilon = double(eps('single'));
        else
            assert(strcmp(precision, 'f64'));
            epsilon = eps;
        end
        got = ricemath.cosmo.(name)(struct(), args{:});
        assert(abs(double(got) - v(3)) <= v(5) * epsilon * abs(v(3)));
        args{1} = NaN;
        check_invalid(name, struct(), args);
        seen = union(seen, {name});
    end
    assert(numel(seen), 7);
end

function rows = reference_rows(path, columns)
    % Read the generated table in place; comments precede its single header row.
    text = fileread(path);
    rows = textscan(text, repmat('%s', 1, columns), 'Delimiter', "\t", ...
                    'CommentStyle', '#', 'Whitespace', '');
    assert(strcmp(rows{1}{1}, 'function'));
    rows = cellfun(@(col) col(2:end), rows, 'UniformOutput', false);
    assert(~isempty(rows{1}));
end

function check_invalid(name, c, args)
    % A wrapper must throw the public invalid-input identifier for a bad argument.
    caught = false;
    try
        ricemath.cosmo.(name)(c, args{:});
    catch err
        assert(strcmp(err.identifier, 'ricemath:cosmo:invalid_input'));
        caught = true;
    end
    assert(caught, ['missing invalid-input error: ' name]);
end
