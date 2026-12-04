function [items, seen, err] = reservoir_offer(items, seen, item, words)
% RESERVOIR_OFFER  C slice operation; vectors use zero-based C order.
%   Inputs: items:u seen:u item:u; T real single/double, u uint64, j uint32, z size.
%   words: uint64 random words in draw order; units: pure numbers.
%   Outputs: items seen; buffers are column vectors; T follows input precision.
%   Buffer lengths: {}
%   Request err after all outputs to return C errors without throwing.
%   Errors: ricemath:sampling:<C kind>; words when the source ends.
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 2
    [items, seen, err] = ricemath_sampling_call('reservoir_offer', words, items, seen, item);
  else
    [items, seen] = ricemath_sampling_call('reservoir_offer', words, items, seen, item);
    err = [];
  end
end
