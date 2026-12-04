function bits = test_shapes(text)
    % TEST_SHAPES  Decode Rust result bits without rounding uint64 values.
    %   Copyright (c) 2026 Kevin J. Rice
    parts = strsplit(text);
    bits = zeros(numel(parts), 1, 'uint64');
    for k = 1:numel(parts)
        bits(k) = bitor(bitshift(uint64(hex2dec(parts{k}(1:8))), 32), ...
                        uint64(hex2dec(parts{k}(9:16))));
    end
end

%!shared words
%! words = repmat(test_shapes('8123456789abcdef'), 128, 1);
%!test
%! % Expected bits below were captured from one direct run of the Rust functions.
%! % Source::next_u64 returned 0x8123456789abcdef on every draw.
%! [x] = ricemath.sampling.shuffle(uint64([1, 2]), words);
%! assert(x, test_shapes('0000000000000001 0000000000000002'));
%! [t, a, total] = ricemath.sampling.alias_build(uint64([1, 3]));
%! assert([t; uint64(a); total], test_shapes( ...
%!     ['0000000000000002 0000000000000004 0000000000000001 ' ...
%!      '0000000000000001 0000000000000004']));
%! [x] = ricemath.sampling.alias_sample(uint64([2, 4]), uint32([1, 1]), uint64(4), words);
%! assert(x, test_shapes('0000000000000001'));
%! [s, lost] = ricemath.sampling.alias_weights_from_float([1, 3]);
%! assert([s; uint64(lost)], test_shapes('2000000000000000 6000000000000000 0000000000000000'));
%! [s, t, a, total] = ricemath.sampling.alias_build_float([1, 3]);
%! assert([s; t; uint64(a); total], test_shapes( ...
%!     ['2000000000000000 6000000000000000 4000000000000000 ' ...
%!      '8000000000000000 0000000000000001 0000000000000001 ' ...
%!      '8000000000000000']));
%! [x] = ricemath.sampling.cholesky_lower([4, 0, 0, 9], 2);
%! assert(typecast(x, 'uint64'), test_shapes( ...
%!     ['4000000000000000 0000000000000000 0000000000000000 ' ...
%!      '4008000000000000']));
%! [x] = ricemath.sampling.multivariate_normal([1, 2], [2, 0, 0, 3], words);
%! assert(typecast(x, 'uint64'), test_shapes('3fd63e5b0330fcfe 3ff0576221325edf'));
%! [x] = ricemath.sampling.unit_sphere(2, words);
%! assert(typecast(x, 'uint64'), test_shapes('bfe6a09e667f3bcd bfe6a09e667f3bcd'));
%! [x] = ricemath.sampling.unit_ball(2, words);
%! assert(typecast(x, 'uint64'), test_shapes('bfe0122a06f98fab bfe0122a06f98fab'));
%! [x] = ricemath.sampling.dirichlet([2, 3], words);
%! assert(typecast(x, 'uint64'), test_shapes('3fd7c116b5be6e33 3fe41f74a520c8e7'));
%! [x] = ricemath.sampling.multinomial(10, [1, 3], words);
%! assert(x, test_shapes('0000000000000000 000000000000000a'));
%! [x] = ricemath.sampling.stratified(2, words);
%! assert(typecast(x, 'uint64'), test_shapes('3fd02468acf13579 3fe8123456789abc'));
%! [x] = ricemath.sampling.latin_hypercube(2, 1, words);
%! assert(typecast(x, 'uint64'), test_shapes('3fd02468acf13579 3fe8123456789abc'));
%! [x] = ricemath.sampling.latin_hypercube_centred(2, 1, words);
%! assert(typecast(x, 'uint64'), test_shapes('3fd0000000000000 3fe8000000000000'));
%! [x] = ricemath.sampling.jittered_grid(2, 1, words);
%! assert(typecast(x, 'uint64'), test_shapes('3fd02468acf13579 3fe8123456789abc'));
%! [x] = ricemath.sampling.choose_sorted(10, 2, words);
%! assert(x, test_shapes('0000000000000004 0000000000000005'));
%! [items, seen] = ricemath.sampling.reservoir_offer(uint64([1, 2]), uint64(2), uint64(7), words);
%! assert([items; seen], test_shapes('0000000000000001 0000000000000007 0000000000000003'));
%! [items, keys, len] = ricemath.sampling.weighted_reservoir_offer( ...
%!     uint64([0, 0]), [0, 0], 0, uint64(7), 1, words);
%! assert([items; len], uint64([7; 0; 1]));
%! assert(typecast(keys, 'uint64'), test_shapes('bfd238e8dfee401f 0000000000000000'));

%!test
%! bad = {@() ricemath.sampling.shuffle(ones(2), words), ...
%!        @() ricemath.sampling.stratified(-1, words), ...
%!        @() ricemath.sampling.shuffle(sparse([1, 2]), words), ...
%!        @() ricemath.sampling.jittered_grid(2, 32, words), ...
%!        @() ricemath.sampling.cholesky_lower([1, 2, 3], 2), ...
%!        @() ricemath.sampling.alias_sample(uint64([1, 2]), uint32(0), 2, words), ...
%!        @() ricemath.sampling.multivariate_normal([1, 2], 1, words), ...
%!        @() ricemath.sampling.weighted_reservoir_offer(uint64([0, 0]), 0, 0, 7, 1, words)};
%! for k = 1:numel(bad)
%!   try
%!     bad{k}();
%!     error('test:missing', 'expected a length error');
%!   catch err
%!     assert(err.identifier, 'ricemath:sampling:invalid_input');
%!   end
%! end

%!test
%! assert(size(ricemath.sampling.shuffle(uint64([]), words)), [0, 1]);
%! assert(size(ricemath.sampling.choose_sorted(0, 0, uint64([]))), [0, 1]);
%! large = bitor(bitshift(uint64(1), 63), uint64(7));
%! [items, seen] = ricemath.sampling.reservoir_offer(uint64(0), uint64(0), large, words);
%! assert(items, large);
%! assert(seen, uint64(1));
%! x = ricemath.sampling.dirichlet(single([2, 3]), words);
%! assert(isa(x, 'single'));
%! assert(size(x), [2, 1]);
%! assert(ricemath.sampling.cholesky_lower(single([4, 0, 0, 9]), 2), single([2; 0; 0; 3]));
%! assert(ricemath.sampling.multinomial(10, single([0, 1]), words), uint64([0; 10]));
%! [items, seen] = ricemath.sampling.reservoir_offer(uint64(0), 0, intmax('int64'), words);
%! assert(items, uint64(intmax('int64')));
%! try
%!   ricemath.sampling.unit_sphere(2, uint64([]));
%!   error('test:missing', 'expected exhausted words');
%! catch err
%!   assert(err.identifier, 'ricemath:sampling:words');
%! end
