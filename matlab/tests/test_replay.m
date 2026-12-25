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
        if strcmp(name, 'latin_hypercube_centered')
            seen{end + 1} = 'latin_hypercube_centred';
        end
        try
            [got, err] = replay_call(row);
            status = 0;
            field = '-';
            if ~isempty(err)
                status = err.status;
                assert(err.argument_position, floor(status / 256) - 1);
                field = strcat(err.field, '-');
                field = field(1:max(1, numel(err.field)));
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
        % von_mises has no native replay rows yet; the C tests cover its exports.
        assert(any(strcmp(name, [seen, 'version', 'von_mises'])), name);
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
    if strcmp(name, 'latin_hypercube_centered')
        legacy = cell(size(values));
        [legacy{:}] = ricemath.sampling.latin_hypercube_centred(inputs{:});
        assert(isequal(values, legacy), 'legacy Latin hypercube results differ');
    end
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
    moved = struct('alias_build', [3, 1, 2], 'alias_build_float', [4, 1, 2, 3], ...
                   'alias_weights_from_float', [2, 1], 'reservoir_skip_next', [3, 1, 2]);
    if isfield(moved, name)
        order = moved.(name);
    end
    for k = order
        v = values{k};
        if isa(v, 'uint32') && any(strcmp(name, {'alias_build', 'alias_build_float'}))
            v = double(v);
        end
        raw_words = isa(v, 'uint64') && ~strcmp(name, 'alias_sample') && ...
                    ~(strcmp(name, 'weighted_reservoir_offer') && k == 3);
        if ~raw_words
            v = typecast(double(v(:)), 'uint64');
        end
        got = [got; v(:)];
    end
end

function [inputs, used, outputs, random] = arguments_for(name, args, raw)
    % Layout letters: r real, u uint64, v real list, w uint64 list, x uint32 list.
    layouts = struct('shuffle', 'w', 'dirichlet', 'v', 'alias_sample', 'wxu', ...
                     'reservoir_offer', 'wuu', 'weighted_reservoir_offer', 'wvrur', ...
                     'multivariate_normal', 'vv', 'multinomial', 'uv', 'cholesky_lower', 'vr');
    counts = struct('alias_build', 3, 'alias_build_float', 4, 'alias_weights_from_float', 2, ...
                    'reservoir_offer', 2, 'weighted_reservoir_offer', 3, 'reservoir_skip_next', 3);
    outputs = 1;
    if isfield(counts, name)
        outputs = counts.(name);
    end
    [kinds, random] = scalar_arguments(name);
    if ischar(kinds)
        used = numel(kinds);
        inputs = num2cell(args(1:used));
        integers = find(kinds == 'u');
        inputs(integers) = num2cell(raw(integers));
        return
    end
    used = numel(args);
    random = false;
    inputs = {args};
    if strcmp(name, 'alias_build')
        inputs = {raw};
    elseif any(strcmp(name, {'latin_hypercube', 'latin_hypercube_centered', ...
                             'latin_hypercube_centred'}))
        inputs = {args(1), args(2) / max(args(1), 1)};
        used = 2;
        random = true;
    elseif isfield(layouts, name)
        random = ~strcmp(name, 'cholesky_lower');
        inputs = {};
        used = 0;
        for t = layouts.(name)
            if any(t == 'ru')
                idx = used + 1;
                used = idx;
            else
                idx = used + 2:used + 1 + args(used + 1);
                used = used + 1 + args(used + 1);
            end
            inputs{end + 1} = select(t, args, raw, idx);
        end
        used = used + any(strcmp(name, {'multivariate_normal', 'multinomial'}));
        if ~random
            inputs{3} = inputs{2} * inputs{2};
            if numel(args) > used
                inputs{3} = args(used + 1);
            end
            used = numel(args);
        end
    end
end

function value = select(kind, args, raw, idx)
    value = args(idx);
    if any(kind == 'uw')
        value = raw(idx);
    elseif kind == 'x'
        value = uint32(value);
    end
end

function [kinds, random] = scalar_arguments(name)
    random = ~strcmp(name, 'uniform_open');
    table = {'r', {'bernoulli', 'chi_squared', 'exponential', 'geometric', 'normal_tail', ...
                   'poisson', 'student_t', 'unit_sphere', 'unit_ball', 'stratified'}
             'rr', {'beta', 'cauchy', 'fisher_f', 'gamma', 'gumbel', 'logistic', 'normal', ...
                    'normal_truncated', 'pareto', 'weibull', 'jittered_grid'}
             'u', {'reservoir_skip_start', 'uniform_below', 'uniform_open'}
             'uu', {'bernoulli_ratio'}
             'ur', {'binomial', 'choose_sorted', 'reservoir_skip_next'}
             'uuu', {'hypergeometric'}
             'rrrr', {'normal_between'}
             '', {'standard_normal', 'uniform_fine'}};
    kinds = [];
    for k = 1:rows(table)
        if any(strcmp(name, table{k, 2}))
            kinds = table{k, 1};
        end
    end
end

%!test
%! test_replay();

%!test
%! saved = getenv('RICEMATH_SAMPLING_RESULTS');
%! setenv('RICEMATH_SAMPLING_RESULTS', '');
%! try
%!   test_replay();
%! catch message
%! end
%! setenv('RICEMATH_SAMPLING_RESULTS', saved);
%! assert(~isempty(strfind(message.message, 'RICEMATH_SAMPLING_RESULTS')));
