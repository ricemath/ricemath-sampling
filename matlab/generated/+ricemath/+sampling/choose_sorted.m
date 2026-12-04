function [out] = choose_sorted(n, count, words)
% CHOOSE_SORTED  C slice operation; vectors are in C index order (zero based).
%   Inputs: n:u count:z; T real single/double, u uint64, j uint32, z size.
%   words: uint64 random words in draw order; units: pure numbers.
%   Outputs: out; buffers are column vectors; T follows input precision.
%   Buffer lengths: {'out': 'count'}
%   Errors: ricemath:sampling:<C kind>; words when the source ends.
%   Copyright (c) 2026 Kevin J. Rice
  [out] = ricemath_sampling_call('choose_sorted', words, n, count);
end
