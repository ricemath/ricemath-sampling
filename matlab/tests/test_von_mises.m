function test_von_mises()
    % TEST_VON_MISES  Compare the mean of cos with tests/fixtures/von_mises.tsv, and one invalid input.
    %   Copyright (c) 2026 Kevin J. Rice
end

%!function rows = reference_rows()
%!  here = fileparts(mfilename('fullpath'));
%!  text = fileread(fullfile(here, '..', '..', 'tests', 'fixtures', 'von_mises.tsv'));
%!  lines = strsplit(text, "\n");
%!  rows = zeros(0, 2);
%!  for k = 1:numel(lines)
%!    f = strsplit(lines{k}, "\t");
%!    if numel(f) >= 3 && strcmp(f{1}, 'von_mises') && str2double(f{2}) >= 0.3 && str2double(f{2}) <= 20
%!      rows(end + 1, :) = [str2double(f{2}), str2double(f{3})];
%!    end
%!  end
%! end

%!test
%! n = 5000;
%! rand('twister', 7);
%! rows = reference_rows();
%! assert(rows(:, 1)', [0.3, 1, 5, 10, 20]);
%! for r = 1:size(rows, 1)
%!   words = typecast(randi(intmax('uint32'), 1, 16 * n, 'uint32'), 'uint64');
%!   for narrow = [false, true]
%!     location = 0.7 * ones(1, n);
%!     concentration = rows(r, 1) * ones(1, n);
%!     if narrow
%!       x = ricemath.sampling.von_mises_f32(single(location), single(concentration), words);
%!       tolerance_extra = 1e-4;
%!     else
%!       x = ricemath.sampling.von_mises(location, concentration, words);
%!       tolerance_extra = 0;
%!     end
%!     c = cos(double(x) - 0.7);
%!     assert(numel(c), n);
%!     assert(all(double(x) > -pi - 1e-6 & double(x) <= pi + 1e-6));
%!     assert(abs(mean(c) - rows(r, 2)) <= 5 * std(c) / sqrt(n) + tolerance_extra);
%!   end
%! end

%!test
%! [x, err] = ricemath.sampling.von_mises(0, -1, ones(1, 8, 'uint64'));
%! assert(isempty(x));
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'concentration');
%! try
%!   ricemath.sampling.von_mises(0, -1, ones(1, 8, 'uint64'));
%!   error('test:missing', 'expected a C error');
%! catch caught
%!   assert(caught.identifier, 'ricemath:sampling:invalid_input');
%! end
