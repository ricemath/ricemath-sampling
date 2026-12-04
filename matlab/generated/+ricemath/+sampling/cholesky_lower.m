function [lower] = cholesky_lower(covariance, n)
% CHOLESKY_LOWER  C slice operation; vectors are in C index order (zero based).
%   Inputs: covariance:T n:z; T real single/double, u uint64, j uint32, z size.
%   words: uint64 random words in draw order; units: pure numbers.
%   Outputs: lower; buffers are column vectors; T follows input precision.
%   Buffer lengths: {'lower': 'covariance'}
%   Errors: ricemath:sampling:<C kind>; words when the source ends.
%   Copyright (c) 2026 Kevin J. Rice
  [lower] = ricemath_sampling_call('cholesky_lower', zeros(0, 1, 'uint64'), covariance, n);
end
