function test_part1()
    % TEST_PART1  Compare scalar bindings with Rust and check the public contract.
    %   TEST_PART1() is run by the Octave test blocks below.
    %   Inputs: RICEMATH_SAMPLING_RESULTS names the native Rust result stream.
    %   Output: none. Errors: assertions report a contract failure.
    %   Copyright (c) 2026 Kevin J. Rice
    fid = fopen(getenv('RICEMATH_SAMPLING_RESULTS'), 'r');
    assert(fid >= 0);
    cleanup = onCleanup(@() fclose(fid));
    seen = {};
    while true
        line = fgetl(fid);
        if ~ischar(line)
            break
        end
        row = strsplit(line);
        if numel(row) < 8 || ~strcmp(row{1}, 'R') || ~strcmp(row{7}, '0')
            continue
        end
        name = row{3};
        key = [row{2} name];
        if ~any(strcmp(name, {'uniform_open', 'exponential', 'standard_normal'})) || ...
                any(strcmp(key, seen))
            continue
        end
        bits = hex_words(row{5});
        if strcmp(name, 'uniform_open')
            actual = ricemath_sampling_call(name, uint64([]), bits);
        elseif strcmp(name, 'exponential')
            rate = typecast(bits(1), 'double');
            if strcmp(row{2}, 'f32')
                rate = single(rate);
            end
            actual = ricemath.sampling.exponential(rate, bits(2:end));
        else
            actual = ricemath.sampling.standard_normal(bits);
        end
        % Expected bits come from one native Rust run, never handwritten values.
        expected = typecast(hex_words(row{6}), 'double');
        if strcmp(row{2}, 'f32') && strcmp(name, 'exponential')
            assert(isa(actual, 'single'));
        end
        assert(isequal(typecast(double(actual), 'uint64'), typecast(expected, 'uint64')));
        seen{end + 1} = key;
    end
    assert(numel(seen) == 6);
end

function words = hex_words(text)
    % HEX_WORDS  Decode full width uint64 words without double rounding.
    %   Copyright (c) 2026 Kevin J. Rice
    parts = strsplit(text, ',');
    words = zeros(1, numel(parts), 'uint64');
    for k = 1:numel(parts)
        words(k) = bitor(bitshift(uint64(hex2dec(parts{k}(1:8))), 32), ...
                         uint64(hex2dec(parts{k}(9:16))));
    end
end

%!test
%! test_part1();
%!test
%! out = ricemath.sampling.normal(reshape(1:6, 2, 3), 0, uint64([]));
%! assert(isequal(size(out), [2 3]));
%! assert(isequal(out, reshape(1:6, 2, 3)));
%!test
%! try
%!   ricemath.sampling.exponential(-1, uint64([]));
%!   error('missing error');
%! catch err
%!   assert(strcmp(err.identifier, 'ricemath:sampling:invalid_input'));
%! end
%!test
%! text = fileread('Cargo.toml');
%! found = regexp(text, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(strcmp(ricemath.sampling.version(), found{1}));
%!test
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status == 0);
%! for name = strsplit(strtrim(names), '\n')
%!   assert(~isempty(which(['ricemath.sampling.' name{1}])));
%! end
