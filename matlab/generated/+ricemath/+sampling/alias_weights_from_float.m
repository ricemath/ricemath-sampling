function [scaled, out] = alias_weights_from_float(weights)
% ALIAS_WEIGHTS_FROM_FLOAT  C slice operation; vectors are in C index order (zero based).
%   Inputs: weights:T; T real single/double, u uint64, j uint32, z size.
%   words: uint64 random words in draw order; units: pure numbers.
%   Outputs: scaled out; buffers are column vectors; T follows input precision.
%   Buffer lengths: {'scaled': 'weights'}
%   Errors: ricemath:sampling:<C kind>; words when the source ends.
%   Copyright (c) 2026 Kevin J. Rice
  [scaled, out] = ricemath_sampling_call('alias_weights_from_float', zeros(0, 1, 'uint64'), weights);
end
