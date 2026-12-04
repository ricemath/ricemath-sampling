function out = jittered_grid(k, d, out_len, words)
% JITTERED_GRID  Sample or evaluate jittered_grid through the C library.
%   OUT = ricemath.sampling.jittered_grid(k, d, out_len, words)
%%   Inputs (real arrays, scalar or one common size; units: none, pure numbers):
%     k  numeric, double or single; the C argument of that name
%     d  numeric, double or single; the C argument of that name
%     out_len  numeric, double or single; the C argument of that name
%     words  uint64 vector, the words of the random source, in order
%   Output: array of the input size; single when an input is single.
%   Errors: ricemath:sampling:<kind name> with the detail text of the C library;
%     ricemath:sampling:words when the words end before the call is done.
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_sampling_call('jittered_grid', words, k, d, out_len);
end
