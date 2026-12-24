function [out, err] = bspline_derivative(t, c, k, x, order, extrapolate)
    % BSPLINE_DERIVATIVE Derivative of a B-spline.
    %   out = ricemath.interp.bspline_derivative(t, c, k, x, order)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     t    real vector, knots, not decreasing; n coefficients need n + k + 1 knots.
    %     c    real vector, coefficients.
    %     k    degree, a whole number from 0 to 7.
    %     x    real scalar, the point (inside the knots).
    %     order  derivative order.
    %     extrapolate  0 (default): error outside the grid; 1: evaluate the end piece.
    %
    %   Result: the derivative at x.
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
        [out, err] = ricemath_interp_call('bspline_derivative', t, c, k, x, order, extrapolate);
    else
        out = ricemath_interp_call('bspline_derivative', t, c, k, x, order, extrapolate);
    end
end
