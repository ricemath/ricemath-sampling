function [out, err] = uniform_open(bits, precision)
% UNIFORM_OPEN  Sample or evaluate uniform_open through the C library.
%   OUT = ricemath.sampling.uniform_open(bits, precision)
%%   Inputs (real arrays, scalar or one common size; units: none, pure numbers):
%     bits  numeric, double or single; the C argument of that name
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
    [out, err] = ricemath_sampling_call('uniform_open', zeros(0, 1, 'uint64'), bits, precision);
  else
    out = ricemath_sampling_call('uniform_open', zeros(0, 1, 'uint64'), bits, precision);
    err = [];
  end
end
