function [out, err] = alias_sample(threshold, alias, total, words)
% ALIAS_SAMPLE  C slice operation; vectors use zero-based C order.
%   Inputs: threshold:u alias:j total:u; T real single/double, u uint64, j uint32, z size.
%   words: uint64 random words in draw order; units: pure numbers.
%   Outputs: out; buffers are column vectors; T follows input precision.
%   Buffer lengths: {}
%   Request err after all outputs to return C errors without throwing.
%   Errors: ricemath:sampling:<C kind>; words when the source ends.
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_sampling_call('alias_sample', words, threshold, alias, total);
  else
    [out] = ricemath_sampling_call('alias_sample', words, threshold, alias, total);
    err = [];
  end
end
