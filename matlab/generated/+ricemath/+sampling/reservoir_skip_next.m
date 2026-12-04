function [out, slot, w, err] = reservoir_skip_next(k, w, words)
% RESERVOIR_SKIP_NEXT  C slice operation; vectors use zero-based C order.
%   Inputs: k:u w:T; T real single/double, u uint64, j uint32, z size.
%   words: uint64 random words in draw order; units: pure numbers.
%   Outputs: out slot w; buffers are column vectors; T follows input precision.
%   Buffer lengths: {}
%   Request err after all outputs to return C errors without throwing.
%   Errors: ricemath:sampling:<C kind>; words when the source ends.
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 3
    [out, slot, w, err] = ricemath_sampling_call('reservoir_skip_next', words, k, w);
  else
    [out, slot, w] = ricemath_sampling_call('reservoir_skip_next', words, k, w);
    err = [];
  end
end
