function [out, err] = standard_normal(words, precision)
% STANDARD_NORMAL  Sample or evaluate standard_normal through the C library.
%   OUT = ricemath.sampling.standard_normal(words, precision)
%%   Inputs (real arrays, scalar or one common size; units: none, pure numbers):
%     words  uint64 vector, the words of the random source, in order
%   Output: array of the input size; single when an input is single.
%   [out, err] returns C errors without throwing; err is empty on success.
%   Errors: ricemath:sampling:<kind name> with the detail text of the C library;
%     ricemath:sampling:words when the words end before the call is done.
%   Copyright (c) 2026 Kevin J. Rice
%   precision: optional 'single' or 'double' (default).
  if nargin < 2
    precision = 'double';
  end
  if nargout > 1
    [out, err] = ricemath_sampling_call('standard_normal', words, precision);
  else
    out = ricemath_sampling_call('standard_normal', words, precision);
    err = [];
  end
end
