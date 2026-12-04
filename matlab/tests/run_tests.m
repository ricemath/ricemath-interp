function failed = run_tests()
    % RUN_TESTS Run test() on every matlab/tests/test_*.m and return the failure count.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    files = dir(fullfile(here, 'test_*.m'));
    failed = 0;
    for k = 1:numel(files)
        [~, name] = fileparts(files(k).name);
        [n, nmax] = test(name, 'quiet');
        printf('%s: %d of %d passed\n', name, n, nmax);
        failed = failed + (nmax - n);
    end
end
