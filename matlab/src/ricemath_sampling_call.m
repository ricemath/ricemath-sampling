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
            args{k} = double(x);
        end
    end
    command = 'call';
    if slice
        command = 'slice';
    end
    [varargout{1:nargout}] = ricemath_sampling_mex(command, name, single_in, words(:), args{:});
end
