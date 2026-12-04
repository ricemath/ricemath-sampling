% TEST_SHAPES  Slice wrappers preserve C/Rust vectors and error identifiers.
% Copyright (c) 2026 Kevin J. Rice

%!test
%! words = repmat(bitshift(uint64(1), 63), 64, 1);
%! assert(ricemath.sampling.shuffle(uint64([1, 2]), words), uint64([1; 2]));
%! assert(ricemath.sampling.cholesky_lower([4, 0, 0, 9], 2), [2; 0; 0; 3]);

%!test
%! try
%!   ricemath.sampling.cholesky_lower([1, 2, 3], 2);
%!   error('test:missing', 'expected a length error');
%! catch err
%!   assert(err.identifier, 'ricemath:sampling:invalid_input');
%! end
