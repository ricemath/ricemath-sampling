function [out, err] = bernoulli_ratio(numerator, denominator, words)
% BERNOULLI_RATIO  Sample or evaluate bernoulli_ratio through the C library.
%   OUT = ricemath.sampling.bernoulli_ratio(numerator, denominator, words)
%%   Inputs (real arrays, scalar or one common size; units: none, pure numbers):
%     numerator  numeric, double or single; the C argument of that name
%     denominator  numeric, double or single; the C argument of that name
%     words  uint64 vector, the words of the random source, in order
%   Output: array of the input size; single when an input is single.
%   [out, err] returns C errors without throwing; err is empty on success.
%   Errors: ricemath:sampling:<kind name> with the detail text of the C library;
%     ricemath:sampling:words when the words end before the call is done.
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_sampling_call('bernoulli_ratio', words, numerator, denominator);
  else
    out = ricemath_sampling_call('bernoulli_ratio', words, numerator, denominator);
    err = [];
  end
end
