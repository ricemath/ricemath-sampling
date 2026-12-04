function varargout = ricemath_sampling_call(name, words, varargin)
    % RICEMATH_SAMPLING_CALL  Call one function of the C library through the MEX gateway.
    %   OUT = ricemath_sampling_call(NAME, WORDS, ARG1, ...)
    %   Inputs: NAME char, the Rust name; WORDS uint64 vector, the words of the random source;
    %     ARG1... real numeric arrays (scalar or one common size).
    %   Output: array of the argument size; single when an argument is single.
    %   Errors: ricemath:sampling:<kind name> with the detail text of the C library.
    %   Copyright (c) 2026 Kevin J. Rice
    if ~isa(words, 'uint64')
        error('ricemath:sampling:words', 'words must be a uint64 array');
    end
    slices = {'shuffle_u64', 'alias_build', 'alias_sample', 'alias_weights_from_float', ...
              'alias_build_float', 'cholesky_lower', 'multivariate_normal', 'unit_sphere', ...
              'unit_ball', 'dirichlet', 'multinomial', 'stratified', 'latin_hypercube', ...
              'latin_hypercube_centred', 'jittered_grid', 'choose_sorted', 'reservoir_offer', ...
              'weighted_reservoir_offer', 'reservoir_skip_next'};
    slice = any(strcmp(name, slices));
    args = cell(1, numel(varargin));
    single_in = false;
    for k = 1:numel(varargin)
        x = varargin{k};
        if ~(isnumeric(x) || islogical(x)) || ~isreal(x)
            error('ricemath:sampling:invalid_input', 'argument %d must be a real numeric array', k);
        end
        single_in = single_in || isa(x, 'single');
        if slice
            args{k} = x;
        else
            args{k} = x;
        end
    end
    command = 'call';
    if slice
        command = 'slice';
    end
    counts = [1, 3, 1, 2, 4, ones(1, 11), 2, 3, 3];
    outputs = 1;
    if slice
        outputs = counts(find(strcmp(name, slices), 1));
    end
    values = cell(1, outputs + 1);
    [values{:}] = ricemath_sampling_mex(command, name, single_in, words(:), args{:});
    err = values{end};
    if ~isempty(err)
        prefixes = {'invalid input', 'no value', 'no convergence'};
        kind = mod(err.status, 256);
        prefix = strrep(err.kind_name, '_', ' ');
        if kind >= 1 && kind <= 3
            prefix = prefixes{kind};
        end
        if ~isempty(err.field)
            prefix = [prefix, ' ', err.field];
        end
        err.message = [prefix, ': ', err.reason];
        values{end} = err;
        if nargout <= outputs
            error(['ricemath:sampling:', err.kind_name], '%s', err.message);
        end
    end
    varargout = values(1:max(1, nargout));
end
