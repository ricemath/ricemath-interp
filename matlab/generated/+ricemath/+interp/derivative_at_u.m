function [out, err] = derivative_at_u(x, y, u_y, xq, order, points)
    % DERIVATIVE_AT_U Derivative of sampled data at one point, with uncertainty.
    %   out = ricemath.interp.derivative_at_u(x, y, u_y, xq, order, points)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     x    real vector, abscissae, strictly increasing.
    %     y    real vector, values at x.
    %     u_y  real vector, standard uncertainty of each value of y (not negative).
    %     xq   real scalar, the query point (inside the grid).
    %     order  derivative order, a whole number from 1.
    %     points  number of stencil points, a whole number.
    %
    %   Result: struct with value and uncertainty.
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
        [out, err] = ricemath_interp_call('derivative_at_u', x, y, u_y, xq, order, points);
    else
        out = ricemath_interp_call('derivative_at_u', x, y, u_y, xq, order, points);
    end
end
