function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage a binary Octave package under out_dir and return its tarball.
    %   mex_file is the compiled gateway for the target Octave platform.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if ~exist(mex_file, 'file')
        error('ricemath:pkg:missing_mex', 'MEX file does not exist: %s', mex_file);
    end
    out_dir = make_absolute_filename(out_dir);
    ancestor = out_dir;
    while ~exist(ancestor, 'dir')
        ancestor = fileparts(ancestor);
    end
    ancestor = canonicalize_file_name(ancestor);
    root = canonicalize_file_name(root);
    if strcmp(ancestor, root) || strncmp(ancestor, [root filesep()], numel(root) + 1)
        error('ricemath:pkg:output_in_tree', 'out_dir must be outside the checkout');
    end
    if ~exist(out_dir, 'dir')
        mkdir(out_dir);
    end
    out_dir = canonicalize_file_name(out_dir);
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, 'Version: ([^\n]+)', 'tokens', 'once');
    name = ['ricemath-interp-' strtrim(version{1})];
    staging = tempname(out_dir);
    mkdir(staging);
    cleanup = onCleanup(@() rmdir(staging, 's'));
    stage = fullfile(staging, name);
    mkdir(stage);
    inst = fullfile(stage, 'inst');
    copyfile(fullfile(root, 'matlab', 'src'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_interp_mex.' mexext()]));
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), stage);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(stage, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), stage);
    copyfile(fullfile(root, 'LICENSE-APACHE'), stage);
    command = ['python3 -I ' shell_quote(fullfile(root, 'tools', 'matlab', 'gen_mex.py')) ...
               ' --list'];
    [status, names] = system(command);
    if status ~= 0
        error('ricemath:pkg:function_list', 'cannot list the generated functions');
    end
    index = fopen(fullfile(stage, 'INDEX'), 'w');
    if index < 0
        error('ricemath:pkg:index', 'cannot write package INDEX');
    end
    close_index = onCleanup(@() fclose(index));
    fprintf(index, 'ricemath-interp >> Interpolation\nInterpolation\n');
    names = strsplit(strtrim(names), sprintf('\n'));
    for k = 1:numel(names)
        fprintf(index, ' ricemath.interp.%s\n', names{k});
    end
    clear close_index;
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, staging);
end

function quoted = shell_quote(value)
    % Quote a path as one POSIX shell argument, including embedded apostrophes.
    quoted = ['''' strrep(value, '''', '''"''"''') ''''];
end
