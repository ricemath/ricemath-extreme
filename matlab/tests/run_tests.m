function failures = run_tests()
    % RUN_TESTS Run test() on every matlab/tests/test_*.m file and return the failure count.
    %   failures = run_tests()
    %
    %   Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    files = dir(fullfile(here, 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        [n, nmax] = test(fullfile(here, files(k).name), 'quiet');
        printf('%s: %d of %d passed\n', files(k).name, n, nmax);
        failures = failures + (nmax - n);
    end
end
