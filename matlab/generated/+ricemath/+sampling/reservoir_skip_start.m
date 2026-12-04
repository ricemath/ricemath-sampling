function [out, err] = reservoir_skip_start(k, words, precision)
% RESERVOIR_SKIP_START  Sample or evaluate reservoir_skip_start through the C library.
%   OUT = ricemath.sampling.reservoir_skip_start(k, words, precision)
%%   Inputs (real arrays, scalar or one common size; units: none, pure numbers):
%     k  numeric, double or single; the C argument of that name
%     words  uint64 vector, the words of the random source, in order
%   Output: array of the input size; single when an input is single.
%   [out, err] returns C errors without throwing; err is empty on success.
%   Errors: ricemath:sampling:<kind name> with the detail text of the C library;
%     ricemath:sampling:words when the words end before the call is done.
%   Copyright (c) 2026 Kevin J. Rice
%   precision: optional 'single' or 'double' (default).
  if nargin < 3
    precision = 'double';
  end
  if nargout > 1
    [out, err] = ricemath_sampling_call('reservoir_skip_start', words, k, precision);
  else
    out = ricemath_sampling_call('reservoir_skip_start', words, k, precision);
    err = [];
  end
end
