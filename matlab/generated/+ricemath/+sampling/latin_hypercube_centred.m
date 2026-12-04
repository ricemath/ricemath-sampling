function [out] = latin_hypercube_centred(n, d, words)
% LATIN_HYPERCUBE_CENTRED  C slice operation; vectors are in C index order (zero based).
%   Inputs: n:z d:z; T real single/double, u uint64, j uint32, z size.
%   words: uint64 random words in draw order; units: pure numbers.
%   Outputs: out; buffers are column vectors; T follows input precision.
%   Buffer lengths: {'out': 'rmx_product(n, d)', 'perm': 'n'}
%   Errors: ricemath:sampling:<C kind>; words when the source ends.
%   Copyright (c) 2026 Kevin J. Rice
  [out] = ricemath_sampling_call('latin_hypercube_centred', words, n, d);
end
