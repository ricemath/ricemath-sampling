function [out, err] = binomial(n, p, words)
% BINOMIAL  Sample or evaluate binomial through the C library.
%   OUT = ricemath.sampling.binomial(n, p, words)
%%   Inputs (real arrays, scalar or one common size; units: none, pure numbers):
%     n  numeric, double or single; the C argument of that name
%     p  numeric, double or single; the C argument of that name
%     words  uint64 vector, the words of the random source, in order
%   Output: array of the input size; single when an input is single.
%   [out, err] returns C errors without throwing; err is empty on success.
%   Errors: ricemath:sampling:<kind name> with the detail text of the C library;
%     ricemath:sampling:words when the words end before the call is done.
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_sampling_call('binomial', words, n, p);
  else
    out = ricemath_sampling_call('binomial', words, n, p);
    err = [];
  end
end
