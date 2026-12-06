function [out, err] = cubic_spline_slopes(x, y, kind, left, right)
    % CUBIC_SPLINE_SLOPES Compute cubic spline slopes.
    %   out = ricemath.interp.cubic_spline_slopes(x, y, kind, left, right)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     x    real vector, strictly increasing grid (unit of the abscissa).
    %     y    real vector, values at x (same length as x; for a grid: second axis).
    %     kind  scalar end code: 0 not-a-knot, 1 natural, 2 clamped, 3 second derivative.
    %     left  scalar left endpoint slope or second derivative (codes 2 or 3).
    %     right  scalar right endpoint slope or second derivative (codes 2 or 3).
    %
    %   Outputs: slopes. Result: column vector, numel(x) elements.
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
        [out, err] = ricemath_interp_call('cubic_spline_slopes', x, y, kind, left, right);
    else
        out = ricemath_interp_call('cubic_spline_slopes', x, y, kind, left, right);
    end
end
