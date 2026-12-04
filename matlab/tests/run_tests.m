function failures = run_tests()
    % RUN_TESTS  Run the %! tests of every matlab/tests/test_*.m file under Octave.
    %   FAILURES = run_tests()
    %   Output: the number of failed tests (0 when all pass).
    %   Errors: none; a failure is counted and printed.
    %   Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    files = dir(fullfile(here, 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        [passed, total] = test(files(k).name(1:end - 2), 'quiet');
        printf('%s: %d of %d passed\n', files(k).name, passed, total);
        failures = failures + (total - passed);
    end
end
