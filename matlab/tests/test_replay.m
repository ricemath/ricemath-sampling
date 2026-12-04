function count = test_replay()
    % TEST_REPLAY  Replay native R lines through the public namespace.
    %   Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_SAMPLING_RESULTS');
    assert(~isempty(path), 'RICEMATH_SAMPLING_RESULTS must name the native results');
    started = tic;
    lines = strsplit(strtrim(fileread(path)), '\n');
    count = 0;
    differences = 0;
    seen = {};
    for line = 1:numel(lines) - 1
        row = strsplit(strtrim(lines{line}));
        assert(numel(row) == 8 && strcmp(row{1}, 'R'), 'invalid R record');
        name = row{3};
        seen{end + 1} = name;
        try
            [got, err] = replay_call(row);
            status = 0;
            field = '-';
            if ~isempty(err)
                status = err.status;
                assert(err.argument_position, floor(status / 256) - 1);
                assert(err.set, uint32(0));
                assert(~any(isfield(err, {'expected', 'found', 'index', ...
                                          'expected_value', 'found_value'})));
                if ~isempty(err.field)
                    field = err.field;
                end
            end
            want = decode(row{6});
            if status == 0 && any(strcmp(name, {'alias_build', 'alias_build_float'}))
                % The native ABI also returns private scratch workspace.
                n = (numel(got) - 1) / (2 + strcmp(name, 'alias_build_float'));
                want = want(1:end - n);
            end
            if status ~= str2double(row{7}) || ~strcmp(field, row{8}) || ...
                    ~isequal(got(:), want(:))
                error('test:replay', 'status %d/%s, field %s/%s or result bits differ', ...
                      status, row{7}, field, row{8});
            end
        catch caught
            differences = differences + 1;
            if differences <= 10
                fprintf('line %d %s: %s\n', line, name, caught.message);
            end
        end
        count = count + 1;
    end
    ending = strsplit(strtrim(lines{end}));
    assert(ending{1}, 'END');
    assert(count, str2double(ending{2}));
    wrappers = dir(fullfile(fileparts(fileparts(mfilename('fullpath'))), ...
                            'generated', '+ricemath', '+sampling', '*.m'));
    for k = 1:numel(wrappers)
        name = wrappers(k).name(1:end - 2);
        if ~strcmp(name, 'version')
            assert(any(strcmp(name, seen)), name);
        end
    end
    fprintf('MATLAB replay: %d rows, %d differences, %.3f seconds\n', ...
            count, differences, toc(started));
    assert(differences, 0);
end

function bits = decode(text)
    bits = zeros(0, 1, 'uint64');
    if strcmp(text, '-')
        return
    end
    chars = reshape([text, ','], 17, []);
    digits = double(chars(1:16, :));
    digits = digits - double('0') - 39 * (digits >= double('a'));
    bits = zeros(size(digits, 2), 1, 'uint64');
    for k = 1:16
        bits = bitor(bitshift(bits, 4), uint64(digits(k, :)'));
    end
end

function [got, err] = replay_call(row)
    name = row{3};
    raw = decode(row{5});
    args = typecast(raw, 'double');
    single_in = strcmp(row{2}, 'f32');
    [inputs, used, outputs, random] = arguments_for(name, args, raw);
    if single_in
        for k = 1:numel(inputs)
            if isa(inputs{k}, 'double')
                inputs{k} = single(inputs{k});
            end
        end
    end
    if random
        inputs{end + 1} = raw(used + 1:end);
    end
    if any(strcmp(name, {'uniform_open', 'uniform_fine', ...
                         'standard_normal', 'reservoir_skip_start'}))
        inputs{end + 1} = 'double';
        if single_in
            inputs{end} = 'single';
        end
    elseif strcmp(name, 'multivariate_normal') || strcmp(name, 'multinomial')
        inputs{end + 1} = args(used);
    end
    fn = str2func(['ricemath.sampling.', name]);
    values = cell(1, outputs + 1);
    [values{:}] = fn(inputs{:});
    err = values{end};
    got = zeros(0, 1, 'uint64');
    if ~isempty(err)
        return
    end
    got = result_bits(name, values(1:outputs));
end

function got = result_bits(name, values)
    got = zeros(0, 1, 'uint64');
    order = 1:numel(values);
    switch name
        case 'alias_build'
            order = [3, 1, 2];
        case 'alias_build_float'
            order = [4, 1, 2, 3];
        case 'alias_weights_from_float'
            order = [2, 1];
        case 'reservoir_skip_next'
            order = [3, 1, 2];
    end
    for k = order
        v = values{k};
        if isa(v, 'uint32') && any(strcmp(name, {'alias_build', 'alias_build_float'}))
            v = double(v);
        end
        if isa(v, 'uint64') && ~strcmp(name, 'alias_sample') && ...
                ~(strcmp(name, 'weighted_reservoir_offer') && k == 3)
            bits = v;
        else
            bits = typecast(double(v(:)), 'uint64');
        end
        got = [got; bits(:)];
    end
end

function [inputs, used, outputs, random] = arguments_for(name, args, raw)
    outputs = 1;
    [kinds, random] = scalar_arguments(name);
    if ~ischar(kinds)
        switch name
            case {'alias_build', 'alias_build_float', 'alias_weights_from_float'}
                inputs = {args};
                if strcmp(name, 'alias_build')
                    inputs = {raw};
                    outputs = 3;
                elseif strcmp(name, 'alias_build_float')
                    outputs = 4;
                else
                    outputs = 2;
                end
                used = numel(args);
                random = false;
                return
            case {'shuffle', 'dirichlet', 'alias_sample', 'reservoir_offer', ...
                  'weighted_reservoir_offer', 'cholesky_lower', ...
                  'multivariate_normal', 'multinomial'}
                [inputs, used, outputs, random] = vectors_for(name, args, raw);
                return
            case {'unit_sphere', 'unit_ball', 'stratified'}
                kinds = 'r';
            case {'latin_hypercube', 'latin_hypercube_centred'}
                d = 0;
                if args(1) ~= 0
                    d = args(2) / args(1);
                end
                inputs = {args(1), d};
                used = 2;
                return
            case 'jittered_grid'
                kinds = 'rr';
            case 'choose_sorted'
                kinds = 'ur';
            case 'reservoir_skip_next'
                kinds = 'ur';
                outputs = 3;
            otherwise
                error('test:unknown', 'unknown function %s', name);
        end
    end
    used = numel(kinds);
    inputs = num2cell(args(1:used));
    integers = find(kinds == 'u');
    inputs(integers) = num2cell(raw(integers));
end

function [kinds, random] = scalar_arguments(name)
    random = ~strcmp(name, 'uniform_open');
    switch name
        case {'bernoulli', 'chi_squared', 'exponential', 'geometric', ...
              'normal_tail', 'poisson', 'student_t'}
            kinds = 'r';
        case {'beta', 'cauchy', 'fisher_f', 'gamma', 'gumbel', 'logistic', ...
              'normal', 'normal_truncated', 'pareto', 'weibull'}
            kinds = 'rr';
        case {'reservoir_skip_start', 'uniform_below', 'uniform_open'}
            kinds = 'u';
        case 'bernoulli_ratio'
            kinds = 'uu';
        case 'binomial'
            kinds = 'ur';
        case 'hypergeometric'
            kinds = 'uuu';
        case 'normal_between'
            kinds = 'rrrr';
        case {'standard_normal', 'uniform_fine'}
            kinds = '';
        otherwise
            kinds = [];
    end
end

function [inputs, used, outputs, random] = vectors_for(name, args, raw)
    outputs = 1;
    random = true;
    first = 2:1 + args(1);
    used = 1 + args(1);
    inputs = {args(first)};
    switch name
        case 'shuffle'
            inputs = {raw(first)};
        case 'dirichlet'
        case 'multinomial'
            first = 3:2 + args(2);
            used = 3 + args(2);
            inputs = {raw(1), args(first)};
        case 'cholesky_lower'
            inputs{2} = args(used + 1);
            inputs{3} = inputs{2} * inputs{2};
            if numel(args) > used + 1
                inputs{3} = args(used + 2);
            end
            random = false;
            used = numel(args);
        case {'alias_sample', 'weighted_reservoir_offer', 'multivariate_normal'}
            second = used + 2:used + 1 + args(used + 1);
            used = used + 1 + args(used + 1);
            inputs{2} = args(second);
            if strcmp(name, 'alias_sample')
                inputs{1} = raw(first);
                inputs{2} = uint32(inputs{2});
                inputs{3} = raw(used + 1);
                used = used + 1;
            elseif strcmp(name, 'weighted_reservoir_offer')
                inputs{1} = raw(first);
                inputs(3:5) = {args(used + 1), raw(used + 2), args(used + 3)};
                used = used + 3;
                outputs = 3;
            else
                used = used + 1;
            end
        case 'reservoir_offer'
            inputs = {raw(first), raw(used + 1), raw(used + 2)};
            used = used + 2;
            outputs = 2;
    end
end

%!test
%! test_replay();

%!test
%! saved = getenv('RICEMATH_SAMPLING_RESULTS');
%! unwind_protect
%!   setenv('RICEMATH_SAMPLING_RESULTS', '');
%!   fail('test_replay()', 'RICEMATH_SAMPLING_RESULTS');
%! unwind_protect_cleanup
%!   setenv('RICEMATH_SAMPLING_RESULTS', saved);
%! end_unwind_protect
