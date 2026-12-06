function test_replay()
    % TEST_REPLAY Replay every native trace through the public package wrappers.
    %   Given RICEMATH_INTERP_RESULTS, compare bits, statuses and every detail field.
    %   Copyright (c) 2026 Kevin J. Rice
    started = tic();
    path = getenv('RICEMATH_INTERP_RESULTS');
    if isempty(path)
        error('test:missing_results', 'RICEMATH_INTERP_RESULTS must name the native results');
    end
    source = textscan(fileread(path), '%s', 'Delimiter', '\n', 'Whitespace', '');
    source = source{1};
    % The shared gate stream keeps its C format for other bindings. Request its
    % extended R records in memory, and verify that the shared records agree.
    if strncmp(source{1}, 'C', 1)
        [status, text] = system('target/debug/examples/fixture_results --matlab');
        check(status, 0);
        lines = textscan(text, '%s', 'Delimiter', '\n', 'Whitespace', '');
        lines = lines{1};
        verify_source(source, lines);
    else
        lines = source;
    end
    names = ricemath_interp_mex('functions');
    functions = cellfun(@(name) str2func(['ricemath.interp.' name]), names, ...
                        'UniformOutput', false);
    seen = false(2, numel(names));
    counts = [0 0];
    differences = 0;
    for k = 1:numel(lines) - 1
        f = ostrsplit(lines{k}, "\t");
        check(numel(f), 17);
        check(f{1}, 'R');
        row = 1 + strcmp(f{2}, 'f32');
        index = find(strcmp(f{5}, names));
        check(~isempty(index));
        seen(row, index) = true;
        counts(row) = counts(row) + 1;
        try
            compare_row(f, functions{index});
        catch failure
            differences = differences + 1;
            if differences <= 10
                fprintf('line %d %s: %s\n', k, f{5}, failure.message);
            end
        end
    end
    check(lines{end}, sprintf('END %d', sum(counts)));
    fprintf('matlab replay: %d lines (f64 %d, f32 %d), %d differences, %.3f seconds\n', ...
            sum(counts), counts(1), counts(2), differences, toc(started));
    check(all(seen(:)));
    check(differences, 0);
end

function verify_source(source, lines)
    % Ensure the detail producer replays exactly the shared fixture stream.
    check(numel(lines), numel(source) + 4);
    for k = 1:numel(source) - 1
        line = lines{k};
        tabs = find(line == char(9), 10, 'first');
        check(numel(tabs), 10);
        check(['C' line(2:tabs(10) - 1)], source{k});
    end
    check(source{end}, sprintf('END %d', numel(source) - 1));
end

function v = decode(text)
    % A dash denotes no elements, including on an error row.
    if strcmp(text, '-')
        v = [];
    else
        parts = ostrsplit(text, ',');
        check(all(cellfun(@numel, parts) == 16));
        v = hex2num(char(parts)).';
    end
end

function compare_row(f, fn)
    % Each R row retains the ten shared columns followed by C detail fields.
    a = decode(f{7});
    if strcmp(f{2}, 'f32')
        a = single(a);
    end
    args = arguments(f{5}, a, str2double(f{6}));
    [r, err] = fn(args{:});
    code = str2double(f{11});
    if code == 0
        check(str2double(f{8}), 0);
        check(isempty(err));
        if isstruct(r)
            values = struct2cell(r);
            r = [values{:}];
        end
        % Checks return logical true, while the native packed ABI has no result.
        if strncmp(f{5}, 'check_', 6)
            check(r);
            check(f{9}, '-');
        else
            check(typecast(double(r(:).'), 'uint64'), typecast(decode(f{9}), 'uint64'));
        end
    else
        check(isempty(r));
        check(err.status, code);
        check(err.code, code);
        check(mod(code, 256), str2double(f{8}));
        kinds = {'too_few_points', 'not_increasing', 'not_finite', 'length_mismatch', ...
                 'buffer_too_short', 'invalid_input', 'outside_grid', 'out_of_range'};
        check(err.kind_name, kinds{mod(code, 256)});
        check(err.set, str2double(f{12}));
        check(err.field, strrep(f{10}, '-', ''));
        check(err.reason, strrep(f{16}, '-', ''));
        check(err.message, f{17});
        check(f{9}, '-');
        fields = {'expected', 'found', 'index', 'expected_value', 'found_value'};
        for k = 1:5
            present = k <= 3 && ~strcmp(f{12 + min(k, 3)}, '-');
            check(isfield(err, fields{k}), present);
            if present
                check(err.(fields{k}), uint64(str2double(f{12 + k})));
            end
        end
    end
end

function args = arguments(name, a, rule)
    % Decode the packed dimensions, slices and trailing public scalar arguments.
    if any(strcmp(name, {'check_grid', 'find_interval'}))
        args = {a(2:end), a(1)};
        return
    elseif strcmp(name, 'check_values')
        args = {a};
        return
    end
    grid = any(strcmp(name, {'bilinear', 'bicubic', 'bicubic_slopes'}));
    integral = ~isempty(strfind(name, '_integral'));
    evaluation = ~isempty(strfind(name, '_eval'));
    spline = strcmp(name, 'cubic_spline_slopes');
    batch = ~isempty(strfind(name, '_values_sorted'));
    offset = evaluation + 2 * (integral || spline || (grid && ~strcmp(name, 'bicubic_slopes')));
    n = double(a(offset + 1));
    tail = offset + 1 + n;
    args = {a(offset + 2:tail)};
    lengths = n;
    if grid
        m = double(a(offset + 2));
        tail = tail + 1;
        args = {a(offset + 3:tail)};
        lengths = [m, n * m];
    end
    if any(strcmp(name, {'cubic_eval', 'cubic_integral', 'cubic_values_sorted'}))
        lengths = [n, n];
    end
    for length = lengths
        args{end + 1} = a(min(tail + 1, end + 1):min(tail + length, end));
        tail = tail + length;
    end
    if grid && numel(args{3}) == n * m
        args{3} = reshape(args{3}, m, n).';
    end
    if strcmp(name, 'bicubic') || batch
        args{end + 1} = a(tail + 1:end);
    end
    args = append_scalars(args, a, rule, spline, integral || ...
                          (grid && ~strcmp(name, 'bicubic_slopes')), evaluation, batch);
end

function args = append_scalars(args, a, rule, spline, pair, evaluation, batch)
    % Append scalars after decoding the common packed arrays.
    if spline
        args = [args, {rule, a(1), a(2)}];
    elseif pair
        args = [args, {a(1), a(2), rule}];
    elseif evaluation
        args = [args, {a(1), rule}];
    elseif batch
        args{end + 1} = rule;
    end
end

function check(actual, expected)
    % A small exact comparator keeps the full replay within the test time budget.
    if nargin == 1
        equal = all(actual(:));
    else
        equal = isequal(actual(:), expected(:));
    end
    if ~equal
        error('test:replay_difference', 'native and wrapper values differ');
    end
end

%!test
%! saved = getenv('RICEMATH_INTERP_RESULTS');
%! unwind_protect
%!   setenv('RICEMATH_INTERP_RESULTS', '');
%!   caught = false;
%!   try
%!     test_replay();
%!   catch failure
%!     caught = true;
%!     assert(~isempty(strfind(failure.message, 'RICEMATH_INTERP_RESULTS')));
%!   end
%!   assert(caught);
%! unwind_protect_cleanup
%!   setenv('RICEMATH_INTERP_RESULTS', saved);
%! end_unwind_protect
%!test
%! test_replay();
