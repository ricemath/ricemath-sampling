function [out, err] = latin_hypercube_centred(n, d, words)
% LATIN_HYPERCUBE_CENTRED  Deprecated: use latin_hypercube_centered.
%   Accepts single/double inputs; returns the same values and errors.
%   Copyright (c) 2026 Kevin J. Rice
  if nargout > 1
    [out, err] = ricemath.sampling.latin_hypercube_centered(n, d, words);
  else
    out = ricemath.sampling.latin_hypercube_centered(n, d, words);
    err = [];
  end
end
