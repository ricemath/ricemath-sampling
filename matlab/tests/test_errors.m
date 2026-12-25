function test_errors()
    % TEST_ERRORS  Error outputs retain C details and Rust Display text.
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function check_throw(fn, args, kind, message)
%!  try
%!    fn(args{:});
%!  catch caught
%!    assert(caught.identifier, ['ricemath:sampling:', kind]);
%!    assert(caught.message, message);
%!    return
%!  end
%!  error('test:missing', 'expected a C error');
%! end

%!test
%! [x, err] = ricemath.sampling.exponential(-1, uint64([]));
%! assert(isempty(x));
%! assert([err.status, err.argument_position], [257, 0]);
%! assert({err.kind_name, err.field, err.set}, {'invalid_input', 'rate', uint32(0)});
%! assert(err.message, ['invalid input rate: ', err.reason]);
%! check_throw(@ricemath.sampling.exponential, {-1, uint64([])}, 'invalid_input', err.message);

%!test
%! [x, err] = ricemath.sampling.normal(2, 0, ones(1, 8, 'uint64'));
%! assert(x, 2);
%! assert(isempty(err));
%! [scaled, lost, err] = ricemath.sampling.alias_weights_from_float([-1, 3]);
%! assert(isempty(scaled) && isempty(lost));
%! assert(err.kind_name, 'invalid_input');

%!test
%! text = fileread(getenv('RICEMATH_SAMPLING_RESULTS'));
%! names = {'pareto', 'unit_sphere'};
%! kinds = {'no_value', 'no_convergence'};
%! for k = 1:2
%!   pattern = ['(?m)^R f64 ', names{k}, ' [^\n]+ ', num2str(k + 1), ' -$'];
%!   line = regexp(text, pattern, 'match', 'once');
%!   assert(~isempty(line));
%!   row = strsplit(line);
%!   bits = test_shapes(strrep(row{5}, ',', ' '));
%!   args = num2cell(typecast(bits(1:3 - k), 'double'));
%!   args{end + 1} = bits(4 - k:end);
%!   fn = str2func(['ricemath.sampling.', names{k}]);
%!   [x, err] = fn(args{:});
%!   assert(isempty(x));
%!   assert([err.status, err.argument_position], [k + 1, -1]);
%!   assert({err.kind_name, err.field, err.set}, {kinds{k}, '', uint32(0)});
%!   check_throw(fn, args, kinds{k}, err.message);
%! end

%!test
%! % The C position counts covariance_len before n; the status must stay 769.
%! [x, err] = ricemath.sampling.cholesky_lower([1, 0, 0, 1], 0);
%! assert(isempty(x));
%! assert([err.status, err.argument_position], [769, 2]);
%! assert({err.field, err.set}, {'n', uint32(0)});
%! check_throw(@ricemath.sampling.cholesky_lower, {[1, 0, 0, 1], 0}, 'invalid_input', err.message);

%!test
%! % von_mises: a negative concentration returns the C status and detail.
%! [x, err] = ricemath.sampling.von_mises(0, -1, ones(1, 64, 'uint64'));
%! assert(isempty(x));
%! assert({err.kind_name, err.field}, {'invalid_input', 'concentration'});
%! check_throw(@ricemath.sampling.von_mises, {0, -1, ones(1, 64, 'uint64')}, ...
%!             'invalid_input', err.message);
%! [y, err] = ricemath.sampling.von_mises(0, 2, uint64(1:64) * uint64(2654435761));
%! assert(isempty(err));
%! assert(y > -pi && y <= pi);
