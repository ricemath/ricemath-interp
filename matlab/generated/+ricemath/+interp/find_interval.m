function [out, err] = find_interval(x, t)
    % FIND_INTERVAL Find the interval of a point.
    %   out = ricemath.interp.find_interval(x, t)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     x    real vector, strictly increasing grid (unit of the abscissa).
    %     t    real array, query points (unit of x); the result keeps its size.
    %
    %   Outputs: index. Result: zero-based interval index (as the C library gives it).
    %
    %   Errors: identifier ricemath:interp:<kind>, kind one of:
    %     too_few_points, not_increasing, not_finite, length_mismatch,
    %     buffer_too_short, invalid_input, outside_grid, out_of_range, null_pointer,
    %     panic, unknown_error
    %   [out, err] returns [] and C error details on failure; err is [] on success.
    %   One output throws with the Rust Display message.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [out, err] = ricemath_interp_call('find_interval', x, t);
    else
        out = ricemath_interp_call('find_interval', x, t);
    end
end
