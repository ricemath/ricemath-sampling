function out = unit_sphere(out_len, words)
% UNIT_SPHERE  Sample or evaluate unit_sphere through the C library.
%   OUT = ricemath.sampling.unit_sphere(out_len, words)
%%   Inputs (real arrays, scalar or one common size; units: none, pure numbers):
%     out_len  numeric, double or single; the C argument of that name
%     words  uint64 vector, the words of the random source, in order
%   Output: array of the input size; single when an input is single.
%   Errors: ricemath:sampling:<kind name> with the detail text of the C library;
%     ricemath:sampling:words when the words end before the call is done.
%   Copyright (c) 2026 Kevin J. Rice
  out = ricemath_sampling_call('unit_sphere', words, out_len);
end
