function test_pkg(folder, mex_file)
    % TEST_PKG Build, install and load a package without the checkout on the path.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        % Package staging must stay outside the checkout even with a local TMPDIR.
        folder = tempname();
        checkout = canonicalize_file_name(root);
        candidate = canonicalize_file_name(fileparts(folder));
        if strcmp(candidate, checkout) || ...
                strncmp(candidate, [checkout filesep()], numel(checkout) + 1)
            folder = tempname('/tmp');
        end
        mkdir(folder);
        saved_config = getenv('XDG_CONFIG_HOME');
        cleanup = onCleanup(@() restore_package(folder, saved_config));
        setenv('XDG_CONFIG_HOME', fullfile(folder, 'config'));
        expression = sprintf('addpath(''%s''); test_pkg(''%s'', ''%s'');', ...
                             strrep(fileparts(mfilename('fullpath')), ...
                                    char(39), [char(39) char(39)]), ...
                             strrep(folder, char(39), [char(39) char(39)]), ...
                             strrep(which('ricemath_interp_mex'), char(39), [char(39) char(39)]));
        command = ['octave --no-gui --no-window-system --norc --quiet --eval ' ...
                   shell_quote(expression)];
        [status, output] = system(command);
        assert(status == 0, 'isolated package test failed: %s', output);
        clear cleanup;
        assert(~exist(folder, 'dir'));
        return
    end
    addpath(fullfile(root, 'matlab', 'pkg'));
    archive = build_pkg(folder, mex_file);
    assert(exist(archive, 'file'), 2);
    unpacked = fullfile(folder, 'unpacked');
    untar(archive, unpacked);
    tok = regexp(fileread(fullfile(root, 'Cargo.toml')), ...
                 'version\s*=\s*"([^"]+)"', 'tokens', 'once');
    stage = fullfile(unpacked, ['ricemath-interp-' tok{1}]);
    assert(fileread(fullfile(stage, 'COPYING')), fileread(fullfile(root, 'LICENSE-MIT')));
    assert(fileread(fullfile(stage, 'LICENSE-APACHE')), ...
           fileread(fullfile(root, 'LICENSE-APACHE')));
    description = fileread(fullfile(stage, 'DESCRIPTION'));
    assert(~isempty(strfind(description, ['Version: ' tok{1}])));
    licence = fileread(fullfile(root, 'LICENSE-MIT'));
    holder = regexp(licence, 'Copyright[^\n]+', 'match', 'once');
    assert(~isempty(strfind(description, ['Author: ' holder])));
    assert(~isempty(strfind(description, ['Maintainer: ' holder])));
    assert(fileread(fullfile(stage, 'LICENSE-MIT')), licence);
    [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0);
    names = strsplit(strtrim(names), sprintf('\n'));
    index = fileread(fullfile(stage, 'INDEX'));
    for k = 1:numel(names)
        assert(~isempty(strfind(index, [' ricemath.interp.' names{k} sprintf('\n')])));
    end
    forbidden = fullfile(root, 'matlab', 'pkg', 'must_not_be_created');
    fail('build_pkg(forbidden, mex_file)', 'out_dir must be outside the checkout');
    assert(~exist(forbidden, 'dir'));
    fail('build_pkg(folder, fullfile(folder, ''missing.mex''))', 'MEX file does not exist');

    pkg('prefix', fullfile(folder, 'installed'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('install', '-local', archive);
    pkg('load', 'ricemath-interp');
    assert(strncmp(which('ricemath_interp_mex'), folder, numel(folder)));
    r = ricemath.interp.linear_eval([0 1], [0 2], 0.5);
    assert(r.value, 1);
    assert(r.derivative, 2);
    pkg('unload', 'ricemath-interp');
    pkg('uninstall', '-local', 'ricemath-interp');
end

function restore_package(folder, saved_config)
    % The child owns package settings; the parent restores its environment.
    setenv('XDG_CONFIG_HOME', saved_config);
    if exist(folder, 'dir')
        rmdir(folder, 's');
    end
end

function quoted = shell_quote(value)
    quoted = [char(39) strrep(value, char(39), [char(39) '"' char(39) '"' char(39)]) ...
              char(39)];
end

%!test
%! test_pkg();
