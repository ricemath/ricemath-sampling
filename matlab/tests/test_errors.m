function test_errors()
    % TEST_ERRORS  Error outputs retain C details and Rust Display text.
    %   Copyright (c) 2026 Kevin J. Rice
end

%!test
%! [x, err] = ricemath.sampling.exponential(-1, uint64([]));
%! assert(isempty(x));
%! assert(err.status, 257);
%! assert(err.kind_name, invalid_input);
%! assert(err.field, rate);
%! assert(err.message, [invalid
