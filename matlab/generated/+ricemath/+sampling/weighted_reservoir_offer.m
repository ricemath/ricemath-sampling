function [items, keys, len] = weighted_reservoir_offer(items, keys, len, item, weight, words)
% WEIGHTED_RESERVOIR_OFFER  C slice operation; vectors are in C index order (zero based).
%   Inputs: items:u keys:T len:z item:u weight:T; T real single/double, u uint64, j uint32, z size.
%   words: uint64 random words in draw order; units: pure numbers.
%   Outputs: items keys len; buffers are column vectors; T follows input precision.
%   Buffer lengths: {}
%   Errors: ricemath:sampling:<C kind>; words when the source ends.
%   Copyright (c) 2026 Kevin J. Rice
  [items, keys, len] = ricemath_sampling_call('weighted_reservoir_offer', words, items, keys, len, item, weight);
end
