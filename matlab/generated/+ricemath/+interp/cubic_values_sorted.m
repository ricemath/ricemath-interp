function [out, err] = cubic_values_sorted(x, y, d, t, extrapolate)
    % CUBIC_VALUES_SORTED Evaluate sorted query points.
    %   out = ricemath.interp.cubic_values_sorted(x, y, d, t)
    %   out = ricemath.interp.cubic_values_sorted(x, y, d, t, extrapolate)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     x    real vector, strictly increasing grid (unit of the abscissa).
    %     y    real vector, values at x (same length as x; for a grid: second axis).
    %     d    real vector, slopes at x (same length as x).
    %     t    real vector, sorted query points; an empty vector is allowed.
    %     extrapolate  0 (default): error outside the grid; 1: evaluate the end piece.
    %
    %   Outputs: values. Result: column vector, numel(t) elements; t must be nondecreasing.
    %
    %   Errors: identifier ricemath:interp:<kind>, kind one of:
    %     too_few_points, not_increasing, not_finite, length_mismatch,
    %     buffer_too_short, invalid_input, outside_grid, out_of_range, null_pointer,
    %     panic, unknown_error
    %   [out, err] returns [] and C error details on failure; err is [] on success.
    %   One output throws with the Rust Display message.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargin < 5
        extrapolate = 0;
    end
    if nargout > 1
        [out, err] = ricemath_interp_call('cubic_values_sorted', x, y, d, t, extrapolate);
    else
        out = ricemath_interp_call('cubic_values_sorted', x, y, d, t, extrapolate);
    end
end
