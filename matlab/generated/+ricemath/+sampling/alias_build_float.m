function [scaled, threshold, alias, out, err] = alias_build_float(weights)
% ALIAS_BUILD_FLOAT  C slice operation; vectors use zero-based C order.
%   Inputs: weights:T; T real single/double, u uint64, j uint32, z size.
%   words: uint64 random words in draw order; units: pure numbers.
%   Outputs: scaled threshold alias out; buffers are column vectors; T follows input precision.
%   Buffer lengths: {'scaled': 'weights', 'threshold': 'weights', 'alias': 'weights', 'work': 'weights'}
%   Request err after all outputs to return C errors without throwing.
%   Errors: ricemath:sampling:<C kind>; words when the source ends.
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 4
    [scaled, threshold, alias, out, err] = ricemath_sampling_call('alias_build_float', zeros(0, 1, 'uint64'), weights);
  else
    [scaled, threshold, alias, out] = ricemath_sampling_call('alias_build_float', zeros(0, 1, 'uint64'), weights);
    err = [];
  end
end
