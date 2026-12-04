function [scaled, threshold, alias, out] = alias_build_float(weights)
% ALIAS_BUILD_FLOAT  C slice operation; vectors are in C index order (zero based).
%   Inputs: weights:T; T real single/double, u uint64, j uint32, z size.
%   words: uint64 random words in draw order; units: pure numbers.
%   Outputs: scaled threshold alias out; buffers are column vectors; T follows input precision.
%   Buffer lengths: {'scaled': 'weights', 'threshold': 'weights', 'alias': 'weights', 'work': 'weights'}
%   Errors: ricemath:sampling:<C kind>; words when the source ends.
%   Copyright (c) 2026 Kevin J. Rice
  [scaled, threshold, alias, out] = ricemath_sampling_call('alias_build_float', zeros(0, 1, 'uint64'), weights);
end
