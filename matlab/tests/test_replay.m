function test_replay()
    % TEST_REPLAY Replay every native trace through the public package wrappers.
    %   Copyright (c) 2026 Kevin J. Rice
    started = tic();
    path = getenv('RICEMATH_INTERP_RESULTS');
    if isempty(path)
        error('test:missing_results', 'RICEMATH_INTERP_RESULTS must name the native results');
    end
    source = textscan(fileread(path), '%s', 'Delimiter', '\n', 'Whitespace', '');
    source = source{1};
    % Extend the shared C stream with native details, then check its shared columns.
    if strncmp(source{1}, 'C', 1)
        [status, text] = system('target/debug/examples/fixture_results --matlab');
        check(status, 0);
        lines = textscan(text, '%s', 'Delimiter', '\n', 'Whitespace', '');
        lines = lines{1};
        check(numel(lines), numel(source) + 4);
        shared = regexprep(lines(1:end - 5), '^R((?:\t[^\t]*){9})\t.*$', 'C$1');
        check(shared, source(1:end - 1));
        check(source{end}, sprintf('END %d', numel(source) - 1));
    else
        lines = source;
    end
    names = ricemath_interp_mex('functions');
    % The spline commands have no trace lines; test_splines.m covers them.
    % The Floater-Hormann commands have no trace lines either; test_rational.m covers them.
    skip = '^(bspline_|smoothing_spline_|floater_hormann|barycentric_rational_)';
    names = names(cellfun('isempty', regexp(names, skip, 'once')));
    % The uncertainty, finite-difference, AAA, n-dimensional grid and scattered-point commands
    % have no trace lines; test_misc.m covers them.
    misc = {'linear_u', 'linear_u_cov', 'linear_u_xq', ...
            'covariance_between_linear', 'cubic_u', 'cubic_u_cov', ...
            'cubic_u_xq', 'covariance_between_cubic', 'pchip_u', ...
            'akima_u', 'pchip_u_xq', 'akima_u_xq', ...
            'fd_weights', 'fd_weights_all_orders', 'fd_stencil_uniform', ...
            'noise_gain', 'derivative_sampled', 'derivative_sampled_u', ...
            'derivative_at', 'derivative_at_u', 'influence_weights_linear', ...
            'influence_weights_cubic', 'aaa_fit', 'aaa_eval', ...
            'linear3', 'tricubic', 'tricubic_slopes', ...
            'linear_nd', 'linear_nd_grad', 'nearest_nd', ...
            'idw_value', 'rbf_fit', 'rbf_value'};
    names = names(~ismember(names, misc));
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

function v = decode(text)
    if strcmp(text, '-')
        v = [];
    else
        v = hex2num(char(ostrsplit(text, ','))).';
    end
end

function compare_row(f, fn)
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
        if strncmp(f{5}, 'check_', 6)
            check(r);
            check(f{9}, '-');
        else
            check(typecast(double(r(:).'), 'uint64'), typecast(decode(f{9}), 'uint64'));
        end
    else
        check(isempty(r));
        kinds = {'too_few_points', 'not_increasing', 'not_finite', 'length_mismatch', ...
                 'buffer_too_short', 'invalid_input', 'outside_grid', 'out_of_range'};
        fields = {'status', 'code', 'kind_name', 'set', 'field', 'reason', 'message'};
        values = {code, code, kinds{mod(code, 256)}, str2double(f{12}), ...
                  strrep(f{10}, '-', ''), strrep(f{16}, '-', ''), f{17}};
        for k = 1:numel(fields)
            check(err.(fields{k}), values{k});
        end
        check(mod(code, 256), str2double(f{8}));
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
    offset = evaluation + 2 * any([integral spline grid * ~strcmp(name, 'bicubic_slopes')]);
    n = double(a(offset + 1));
    tail = offset + 1;
    lengths = [n, n];
    if grid
        m = double(a(offset + 2));
        tail = tail + 1;
        lengths = [n, m, n * m];
    end
    if any(strcmp(name, {'cubic_eval', 'cubic_integral', 'cubic_values_sorted'}))
        lengths(end + 1) = n;
    end
    args = {};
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
    if spline
        args = [args, {rule, a(1), a(2)}];
    elseif any([offset batch])
        args = [args, num2cell(a(1:offset)), {rule}];
    end
end

function check(actual, expected)
    if nargin == 1
        actual = all(actual(:));
        expected = true;
    end
    if ~isequal(actual(:), expected(:))
        error('test:replay_difference', 'native and wrapper values differ');
    end
end

%!test
%! saved = getenv('RICEMATH_INTERP_RESULTS');
%! unwind_protect
%!   setenv('RICEMATH_INTERP_RESULTS', '');
%!   fail('test_replay()', 'RICEMATH_INTERP_RESULTS');
%! unwind_protect_cleanup
%!   setenv('RICEMATH_INTERP_RESULTS', saved);
%! end_unwind_protect
%!test
%! test_replay();
