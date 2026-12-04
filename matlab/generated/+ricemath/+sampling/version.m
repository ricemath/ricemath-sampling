function text = version()
% VERSION  Version text of the C library.
%   TEXT = ricemath.sampling.version()
%   Output: char row vector.
%   Errors: none.
%   Copyright (c) 2026 Kevin J. Rice
  text = ricemath_sampling_mex('version');
end
