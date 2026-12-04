function [out, slot, w] = reservoir_skip_next(k, w, words)
% RESERVOIR_SKIP_NEXT  C slice operation; vectors are in C index order (zero based).
%   Inputs: k:u w:T; T real single/double, u uint64, j uint32, z size.
%   words: uint64 random words in draw order; units: pure numbers.
%   Outputs: out slot w; buffers are column vectors; T follows input precision.
%   Buffer lengths: {}
%   Errors: ricemath:sampling:<C kind>; words when the source ends.
%   Copyright (c) 2026 Kevin J. Rice
  [out, slot, w] = ricemath_sampling_call('reservoir_skip_next', words, k, w);
end
