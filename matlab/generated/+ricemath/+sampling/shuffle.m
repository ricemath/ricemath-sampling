function [items, err] = shuffle(items, words)
% SHUFFLE  C slice operation; vectors use zero-based C order.
%   Inputs: items:u; T real single/double, u uint64, j uint32, z size.
%   words: uint64 random words in draw order; units: pure numbers.
%   Outputs: items; buffers are column vectors; T follows input precision.
%   Buffer lengths: {}
%   Request err after all outputs to return C errors without throwing.
%   Errors: ricemath:sampling:<C kind>; words when the source ends.
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [items, err] = ricemath_sampling_call('shuffle_u64', words, items);
  else
    [items] = ricemath_sampling_call('shuffle_u64', words, items);
    err = [];
  end
end
