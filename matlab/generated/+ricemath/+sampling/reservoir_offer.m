function [items, seen] = reservoir_offer(items, seen, item, words)
% RESERVOIR_OFFER  C slice operation; vectors are in C index order (zero based).
%   Inputs: items:u seen:u item:u; T real single/double, u uint64, j uint32, z size.
%   words: uint64 random words in draw order; units: pure numbers.
%   Outputs: items seen; buffers are column vectors; T follows input precision.
%   Buffer lengths: {}
%   Errors: ricemath:sampling:<C kind>; words when the source ends.
%   Copyright (c) 2026 Kevin J. Rice
  [items, seen] = ricemath_sampling_call('reservoir_offer', words, items, seen, item);
end
