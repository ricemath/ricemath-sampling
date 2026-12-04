function [out] = multivariate_normal(mean, lower, words)
% MULTIVARIATE_NORMAL  C slice operation; vectors are in C index order (zero based).
%   Inputs: mean:T lower:T; T real single/double, u uint64, j uint32, z size.
%   words: uint64 random words in draw order; units: pure numbers.
%   Outputs: out; buffers are column vectors; T follows input precision.
%   Buffer lengths: {'out': 'mean'}
%   Errors: ricemath:sampling:<C kind>; words when the source ends.
%   Copyright (c) 2026 Kevin J. Rice
  [out] = ricemath_sampling_call('multivariate_normal', words, mean, lower);
end
