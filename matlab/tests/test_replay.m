function test_replay()
    % TEST_REPLAY Replay every native trace through the public package wrappers.
    %   Given RICEMATH_INTERP_RESULTS, compare bits, statuses and every detail field.
    %   Copyright (c) 2026 Kevin J. Rice
    total = tic();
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
    fprintf('matlab replay: loaded %d records in %.3f seconds\n', numel(lines) - 1, toc(total));
    started = tic();
    names = ricemath_interp_mex('functions');
    functions = cellfun(@(name) str2func(['ricemath.interp.' name]), names, ...
                        'UniformOutput', false);
    seen = false(2, numel(names));
    counts = [0 0];
    differences = 0;
    for k = 1:numel(lines) - 1
        if mod(k, 4000) == 0
            fprintf('matlab replay: line %d, %.3f seconds\n', k, toc(started));
        end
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
        check(err.field, empty_text(f{10}));
        check(err.reason, empty_text(f{16}));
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

function text = empty_text(text)
    % Text uses the same absent-field sentinel as numeric lists.
    if strcmp(text, '-')
        text = '';
    end
end

function args = arguments(name, a, rule)
    % Convert the native packed call into the public wrapper's argument list.
    switch name
        case 'check_grid'
            args = {a(2:end), a(1)};
        case 'check_values'
            args = {a};
        case 'find_interval'
            args = {a(2:end), a(1)};
        case {'bilinear', 'bicubic', 'bicubic_slopes'}
            args = grid_arguments(name, a, rule);
        otherwise
            args = curve_arguments(name, a, rule);
    end
end

function args = grid_arguments(name, a, rule)
    % MATLAB's first axis is contiguous; the C grid has its second axis contiguous.
    offset = 2 * ~strcmp(name, 'bicubic_slopes');
    n = double(a(offset + 1));
    m = double(a(offset + 2));
    tail = offset + 2 + n + m;
    z = a(tail + 1:min(tail + n * m, end));
    if numel(z) == n * m
        z = reshape(z, m, n).';
    end
    args = {a(offset + 3:offset + 2 + n), a(offset + 3 + n:tail), z};
    if strcmp(name, 'bicubic')
        args{end + 1} = a(tail + n * m + 1:end);
    end
    if offset ~= 0
        args = [args, {a(1), a(2), rule}];
    end
end

function args = curve_arguments(name, a, rule)
    % A short value slice consumes the tail, as in the native fixture producer.
    offset = 0;
    if any(strcmp(name, {'linear_eval', 'cubic_eval'}))
        offset = 1;
    elseif any(strcmp(name, {'linear_integral', 'cubic_integral', 'cubic_spline_slopes'}))
        offset = 2;
    end
    n = double(a(offset + 1));
    tail = offset + 1 + n;
    args = {a(offset + 2:tail), a(tail + 1:min(tail + n, end))};
    tail = tail + n;
    cubic = any(strcmp(name, {'cubic_eval', 'cubic_integral', 'cubic_values_sorted'}));
    if cubic
        args{end + 1} = a(min(tail + 1, end + 1):min(tail + n, end));
        tail = tail + n;
    end
    args = curve_tail(args, name, a, tail, rule);
end

function args = curve_tail(args, name, a, tail, rule)
    % Scalar arguments precede the packed arrays and follow them in the public API.
    if strcmp(name, 'cubic_spline_slopes')
        args = [args, {rule, a(1), a(2)}];
    elseif any(strcmp(name, {'linear_values_sorted', 'cubic_values_sorted'}))
        args = [args, {a(tail + 1:end), rule}];
    elseif any(strcmp(name, {'linear_integral', 'cubic_integral'}))
        args = [args, {a(1), a(2), rule}];
    elseif any(strcmp(name, {'linear_eval', 'cubic_eval'}))
        args = [args, {a(1), rule}];
    end
end

function check(actual, expected)
    % A small exact comparator keeps the full replay within the test time budget.
    if nargin == 1
        equal = all(actual(:));
    else
        if ischar(actual)
            equal = strcmp(actual, expected);
        else
            equal = numel(actual) == numel(expected) && all(actual(:) == expected(:));
        end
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
