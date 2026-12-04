function [out, err] = normal(mean, standard_deviation, words)
% NORMAL  Sample or evaluate normal through the C library.
%   OUT = ricemath.sampling.normal(mean, standard_deviation, words)
%%   Inputs (real arrays, scalar or one common size; units: none, pure numbers):
%     mean  numeric, double or single; the C argument of that name
%     standard_deviation  numeric, double or single; the C argument of that name
%     words  uint64 vector, the words of the random source, in order
%   Output: array of the input size; single when an input is single.
%   [out, err] returns C errors without throwing; err is empty on success.
%   Errors: ricemath:sampling:<kind name> with the detail text of the C library;
%     ricemath:sampling:words when the words end before the call is done.
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_sampling_call('normal', words, mean, standard_deviation);
  else
    out = ricemath_sampling_call('normal', words, mean, standard_deviation);
    err = [];
  end
end
