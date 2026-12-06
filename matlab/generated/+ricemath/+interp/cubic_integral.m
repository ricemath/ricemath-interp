function [out, err] = cubic_integral(x, y, d, a, b, extrapolate)
    % CUBIC_INTEGRAL Integrate a cubic Hermite interpolant.
    %   out = ricemath.interp.cubic_integral(x, y, d, a, b)
    %   out = ricemath.interp.cubic_integral(x, y, d, a, b, extrapolate)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     x    real vector, strictly increasing grid (unit of the abscissa).
    %     y    real vector, values at x (same length as x; for a grid: second axis).
    %     d    real vector, slopes at x (same length as x).
    %     a    real array, lower limit (unit of x).
    %     b    real array, upper limit (unit of x).
    %     extrapolate  0 (default): error outside the grid; 1: evaluate the end piece.
    %
    %   Outputs: integral. Result: integral from a to b.
    %
    %   Errors: identifier ricemath:interp:<kind>, kind one of:
    %     too_few_points, not_increasing, not_finite, length_mismatch,
    %     buffer_too_short, invalid_input, outside_grid, out_of_range, null_pointer,
    %     panic, unknown_error
    %   [out, err] returns [] and C error details on failure; err is [] on success.
    %   One output throws with the Rust Display message.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargin < 6
        extrapolate = 0;
    end
    if nargout > 1
        [out, err] = ricemath_interp_call('cubic_integral', x, y, d, a, b, extrapolate);
    else
        out = ricemath_interp_call('cubic_integral', x, y, d, a, b, extrapolate);
    end
end
