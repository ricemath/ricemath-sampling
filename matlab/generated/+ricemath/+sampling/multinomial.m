function [out, err] = multinomial(n, weights, words, count)
% MULTINOMIAL  C slice operation; vectors use zero-based C order.
%   Inputs: n:u weights:T count:z; T real single/double, u uint64, j uint32, z size.
%   words: uint64 random words in draw order; units: pure numbers.
%   Outputs: out; buffers are column vectors; T follows input precision.
%   Buffer lengths: {'out': 'count'}
%   Request err after all outputs to return C errors without throwing.
%   count: optional output length; default numel(weights).
%   Errors: ricemath:sampling:<C kind>; words when the source ends.
%   Copyright (c) 2026 Kevin J. Rice
  if nargin < 4
    count = numel(weights);
  end
  if nargout > 1
    [out, err] = ricemath_sampling_call('multinomial', words, n, weights, count);
  else
    [out] = ricemath_sampling_call('multinomial', words, n, weights, count);
    err = [];
  end
end
