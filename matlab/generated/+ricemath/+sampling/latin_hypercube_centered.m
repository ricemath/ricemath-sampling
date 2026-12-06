function [out, err] = latin_hypercube_centered(n, d, words)
% LATIN_HYPERCUBE_CENTERED  C slice operation; vectors use zero-based C order.
%   Inputs: n:z d:z; T real single/double, u uint64, j uint32, z size.
%   words: uint64 random words in draw order; units: pure numbers.
%   Outputs: out; buffers are column vectors; T follows input precision.
%   Buffer lengths: {'out': 'rmx_product(n, d)', 'perm': 'n'}
%   Request err after all outputs to return C errors without throwing.
%   Errors: ricemath:sampling:<C kind>; words when the source ends.
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_sampling_call('latin_hypercube_centered', words, n, d);
  else
    [out] = ricemath_sampling_call('latin_hypercube_centered', words, n, d);
    err = [];
  end
end
