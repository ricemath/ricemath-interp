function test_pkg()
    % TEST_PKG Build, install and load a package without the checkout on the path.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    saved_path = path();
    saved_list = pkg('local_list');
    [saved_prefix, saved_arch] = pkg('prefix');
    folder = tempname();
    mkdir(folder);
    cleanup = onCleanup(@() restore_package(folder, saved_path, saved_list, ...
                                           saved_prefix, saved_arch));
    addpath(fullfile(root, 'matlab', 'pkg'));
    archive = build_pkg(folder, which('ricemath_interp_mex'));
    assert(exist(archive, 'file'), 2);
    unpacked = fullfile(folder, 'unpacked');
    untar(archive, unpacked);
    tok = regexp(fileread(fullfile(root, 'Cargo.toml')), ...
                 'version\s*=\s*"([^"]+)"', 'tokens', 'once');
    stage = fullfile(unpacked, ['ricemath-interp-' tok{1}]);
    assert(fileread(fullfile(stage, 'COPYING')), fileread(fullfile(root, 'LICENSE-MIT')));
    assert(fileread(fullfile(stage, 'LICENSE-APACHE')), ...
           fileread(fullfile(root, 'LICENSE-APACHE')));
    assert(~isempty(strfind(fileread(fullfile(stage, 'INDEX')), 'ricemath.interp.bilinear')));
    pkg('prefix', fullfile(folder, 'installed'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
           fileparts(which('ricemath_interp_mex')));
    clear ricemath_interp_mex;
    pkg('load', 'ricemath-interp');
    assert(strncmp(which('ricemath_interp_mex'), folder, numel(folder)));
    r = ricemath.interp.linear_eval([0 1], [0 2], 0.5);
    assert(r.value, 1);
    assert(r.derivative, 2);
    pkg('unload', 'ricemath-interp');
    pkg('uninstall', '-local', 'ricemath-interp');
    clear cleanup;
    assert(~exist(folder, 'dir'));
end

function restore_package(folder, saved_path, saved_list, saved_prefix, saved_arch)
    % Restore process settings even when package installation or a call fails.
    clear ricemath_interp_mex;
    path(saved_path);
    pkg('local_list', saved_list);
    pkg('prefix', saved_prefix, saved_arch);
    if exist(folder, 'dir')
        rmdir(folder, 's');
    end
end

%!test
%! test_pkg();
