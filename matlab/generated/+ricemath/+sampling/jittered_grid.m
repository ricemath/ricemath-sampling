function [out] = jittered_grid(k, d, words)
% JITTERED_GRID  C slice operation; vectors are in C index order (zero based).
%   Inputs: k:j d:z; T real single/double, u uint64, j uint32, z size.
%   words: uint64 random words in draw order; units: pure numbers.
%   Outputs: out; buffers are column vectors; T follows input precision.
%   Buffer lengths: {'out': 'rmx_grid(k, d)'}
%   Errors: ricemath:sampling:<C kind>; words when the source ends.
%   Copyright (c) 2026 Kevin J. Rice
  [out] = ricemath_sampling_call('jittered_grid', words, k, d);
end
