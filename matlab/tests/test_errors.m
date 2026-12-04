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

%!test
%! text = fileread(getenv('RICEMATH_SAMPLING_RESULTS'));
%! names = {'pareto', 'unit_sphere'};
%! kinds = {'no_value', 'no_convergence'};
%! prefixes = {'no value: ', 'no convergence: '};
%! for k = 1:2
%!   pattern = ['(?m)^R f64 ', names{k}, ' [^\n]+ ', num2str(k + 1), ' -$'];
%!   line = regexp(text, pattern, 'match', 'once');
%!   assert(~isempty(line));
%!   row = strsplit(line);
%!   bits = test_shapes(strrep(row{5}, ',', ' '));
%!   n = 3 - k;
%!   args = num2cell(typecast(bits(1:n), 'double'));
%!   args{end + 1} = bits(n + 1:end);
%!   fn = str2func(['ricemath.sampling.', names{k}]);
%!   [x, err] = fn(args{:});
%!   assert(isempty(x));
%!   assert(err.status, k + 1);
%!   assert(err.kind_name, kinds{k});
%!   assert(err.field, '');
%!   assert(err.argument_position, -1);
%!   assert(err.set, uint32(0));
%!   assert(err.message, [prefixes{k}, err.reason]);
%!   try
%!     fn(args{:});
%!     error('test:missing', 'expected a C error');
%!   catch caught
%!     assert(caught.identifier, ['ricemath:sampling:', kinds{k}]);
%!     assert(caught.message, err.message);
%!   end
%! end

%!test
%! % The C position counts covariance_len before n; the status must stay 769.
%! [x, err] = ricemath.sampling.cholesky_lower([1, 0, 0, 1], 0);
%! assert(isempty(x));
%! assert(err.status, 769);
%! assert(err.argument_position, 2);
%! assert(err.field, "n");
%! assert(err.set, uint32(0));
%! try
%!   ricemath.sampling.cholesky_lower([1, 0, 0, 1], 0);
%!   error("test:missing", "expected a C error");
%! catch caught
%!   assert(caught.identifier, "ricemath:sampling:invalid_input");
%!   assert(caught.message, err.message);
%! end
