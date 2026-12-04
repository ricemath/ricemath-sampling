function [items] = shuffle(items, words)
% SHUFFLE  C slice operation; vectors are in C index order (zero based).
%   Inputs: items:u; T real single/double, u uint64, j uint32, z size.
%   words: uint64 random words in draw order; units: pure numbers.
%   Outputs: items; buffers are column vectors; T follows input precision.
%   Buffer lengths: {}
%   Errors: ricemath:sampling:<C kind>; words when the source ends.
%   Copyright (c) 2026 Kevin J. Rice
  [items] = ricemath_sampling_call('shuffle_u64', words, items);
end
