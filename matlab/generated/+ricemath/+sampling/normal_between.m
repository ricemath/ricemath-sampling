function [out, err] = normal_between(mean, std_dev, lower, upper, words)
% NORMAL_BETWEEN  Sample or evaluate normal_between through the C library.
%   OUT = ricemath.sampling.normal_between(mean, std_dev, lower, upper, words)
%%   Inputs (real arrays, scalar or one common size; units: none, pure numbers):
%     mean  numeric, double or single; the C argument of that name
%     std_dev  numeric, double or single; the C argument of that name
%     lower  numeric, double or single; the C argument of that name
%     upper  numeric, double or single; the C argument of that name
%     words  uint64 vector, the words of the random source, in order
%   Output: array of the input size; single when an input is single.
%   [out, err] returns C errors without throwing; err is empty on success.
%   Errors: ricemath:sampling:<kind name> with the detail text of the C library;
%     ricemath:sampling:words when the words end before the call is done.
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_sampling_call('normal_between', words, mean, std_dev, lower, upper);
  else
    out = ricemath_sampling_call('normal_between', words, mean, std_dev, lower, upper);
    err = [];
  end
end
