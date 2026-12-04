function [out, err] = chi_squared(degrees_of_freedom, words)
% CHI_SQUARED  Sample or evaluate chi_squared through the C library.
%   OUT = ricemath.sampling.chi_squared(degrees_of_freedom, words)
%%   Inputs (real arrays, scalar or one common size; units: none, pure numbers):
%     degrees_of_freedom  numeric, double or single; the C argument of that name
%     words  uint64 vector, the words of the random source, in order
%   Output: array of the input size; single when an input is single.
%   [out, err] returns C errors without throwing; err is empty on success.
%   Errors: ricemath:sampling:<kind name> with the detail text of the C library;
%     ricemath:sampling:words when the words end before the call is done.
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath_sampling_call('chi_squared', words, degrees_of_freedom);
  else
    out = ricemath_sampling_call('chi_squared', words, degrees_of_freedom);
    err = [];
  end
end
