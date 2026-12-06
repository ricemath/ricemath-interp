function [out, err] = linear_eval(x, y, t, extrapolate)
    % LINEAR_EVAL Evaluate a linear interpolant.
    %   out = ricemath.interp.linear_eval(x, y, t)
    %   out = ricemath.interp.linear_eval(x, y, t, extrapolate)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     x    real vector, strictly increasing grid (unit of the abscissa).
    %     y    real vector, values at x (same length as x; for a grid: second axis).
    %     t    real array, query points (unit of x); the result keeps its size.
    %     extrapolate  0 (default): error outside the grid; 1: evaluate the end piece.
    %
    %   Outputs: value, derivative. Result: struct, size of t.
    %
    %   Errors: identifier ricemath:interp:<kind>, kind one of:
    %     too_few_points, not_increasing, not_finite, length_mismatch,
    %     buffer_too_short, invalid_input, outside_grid, out_of_range, null_pointer,
    %     panic, unknown_error
    %   [out, err] returns [] and C error details on failure; err is [] on success.
    %   One output throws with the Rust Display message.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargin < 4
        extrapolate = 0;
    end
    if nargout > 1
        [out, err] = ricemath_interp_call('linear_eval', x, y, t, extrapolate);
    else
        out = ricemath_interp_call('linear_eval', x, y, t, extrapolate);
    end
end
