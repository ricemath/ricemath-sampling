function [out, err] = unit_sphere(count, words)
% UNIT_SPHERE  C slice operation; vectors use zero-based C order.
%   Inputs: count:z; T real single/double, u uint64, j uint32, z size.
%   words: uint64 random words in draw order; units: pure numbers.
%   Outputs: out; buffers are column vectors; T follows input precision.
%   Buffer lengths: {'out': 'count'}
%   Request err after all outputs to return C errors without throwing.
%   Errors: ricemath:sampling:<C kind>; words when the source ends.
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_sampling_call('unit_sphere', words, count);
  else
    [out] = ricemath_sampling_call('unit_sphere', words, count);
    err = [];
  end
end
