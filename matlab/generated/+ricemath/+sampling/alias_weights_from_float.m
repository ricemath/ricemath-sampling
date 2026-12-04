function [scaled, out, err] = alias_weights_from_float(weights)
% ALIAS_WEIGHTS_FROM_FLOAT  C slice operation; vectors use zero-based C order.
%   Inputs: weights:T; T real single/double, u uint64, j uint32, z size.
%   words: uint64 random words in draw order; units: pure numbers.
%   Outputs: scaled out; buffers are column vectors; T follows input precision.
%   Buffer lengths: {'scaled': 'weights'}
%   Request err after all outputs to return C errors without throwing.
%   Errors: ricemath:sampling:<C kind>; words when the source ends.
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 2
    [scaled, out, err] = ricemath_sampling_call('alias_weights_from_float', zeros(0, 1, 'uint64'), weights);
  else
    [scaled, out] = ricemath_sampling_call('alias_weights_from_float', zeros(0, 1, 'uint64'), weights);
    err = [];
  end
end
