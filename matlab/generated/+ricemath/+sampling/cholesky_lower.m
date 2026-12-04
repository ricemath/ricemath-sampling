function [lower, err] = cholesky_lower(covariance, n, count)
% CHOLESKY_LOWER  C slice operation; vectors use zero-based C order.
%   Inputs: covariance:T n:z count:z; T real single/double, u uint64, j uint32, z size.
%   words: uint64 random words in draw order; units: pure numbers.
%   Outputs: lower; buffers are column vectors; T follows input precision.
%   Buffer lengths: {'lower': 'count'}
%   Request err after all outputs to return C errors without throwing.
%   count: optional output length; default n * n.
%   Errors: ricemath:sampling:<C kind>; words when the source ends.
%   Copyright (c) 2026 Kevin J. Rice
  if nargin < 3
    count = n * n;
  end
  if nargout > 1
    [lower, err] = ricemath_sampling_call('cholesky_lower', zeros(0, 1, 'uint64'), covariance, n, count);
  else
    [lower] = ricemath_sampling_call('cholesky_lower', zeros(0, 1, 'uint64'), covariance, n, count);
    err = [];
  end
end
