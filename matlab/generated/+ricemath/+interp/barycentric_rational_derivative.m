function [out, err] = barycentric_rational_derivative(x, y, w, t, extrapolate)
    % BARYCENTRIC_RATIONAL_DERIVATIVE Derivative of a barycentric rational interpolant.
    %   out = ricemath.interp.barycentric_rational_derivative(x, y, w, t)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     x    real vector, abscissae, strictly increasing.
    %     y    real vector, values at x.
    %     w    real vector, weights from floater_hormann_weights.
    %     t    real scalar, the point (unit of x).
    %     extrapolate  0 (default): error outside the grid; 1: evaluate the end piece.
    %
    %   Result: the first derivative at t.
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
        [out, err] = ricemath_interp_call('barycentric_rational_derivative', x, y, w, t, extrapolate);
    else
        out = ricemath_interp_call('barycentric_rational_derivative', x, y, w, t, extrapolate);
    end
end
