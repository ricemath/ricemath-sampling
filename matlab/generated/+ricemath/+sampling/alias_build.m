function [threshold, alias, out] = alias_build(weights)
% ALIAS_BUILD  C slice operation; vectors are in C index order (zero based).
%   Inputs: weights:u; T real single/double, u uint64, j uint32, z size.
%   words: uint64 random words in draw order; units: pure numbers.
%   Outputs: threshold alias out; buffers are column vectors; T follows input precision.
%   Buffer lengths: {'threshold': 'weights', 'alias': 'weights', 'work': 'weights'}
%   Errors: ricemath:sampling:<C kind>; words when the source ends.
%   Copyright (c) 2026 Kevin J. Rice
  [threshold, alias, out] = ricemath_sampling_call('alias_build', zeros(0, 1, 'uint64'), weights);
end
