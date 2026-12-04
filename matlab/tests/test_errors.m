function test_errors()
    % TEST_ERRORS  Error outputs retain C details and Rust Display text.
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! [x, err] = ricemath.sampling.exponential(-1, uint64([]));
%! assert(isempty(x));
%! assert(err.status, 257);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'rate');
%! assert(err.message, ['invalid input rate: ', err.reason]);
%! assert(err.set, uint32(0));
%! assert(err.argument_position, 0);
%! assert(~isfield(err, 'expected'));
%! try
%!   ricemath.sampling.exponential(-1, uint64([]));
%!   error('test:missing', 'expected a C error');
%! catch caught
%!   assert(caught.identifier, 'ricemath:sampling:invalid_input');
%!   assert(caught.message, err.message);
%! end

%!test
%! [x, err] = ricemath.sampling.normal(2, 0, ones(1, 8, 'uint64'));
%! assert(x, 2);
%! assert(isempty(err));
%! [scaled, lost, err] = ricemath.sampling.alias_weights_from_float([1, 3]);
%! assert(numel(scaled), 2);
%! assert(lost, uint32(0));
%! assert(isempty(err));
%! [scaled, lost, err] = ricemath.sampling.alias_weights_from_float([-1, 3]);
%! assert(isempty(scaled) && isempty(lost));
%! assert(err.kind_name, 'invalid_input');
