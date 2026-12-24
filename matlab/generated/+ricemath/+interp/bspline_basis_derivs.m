function [out, err] = bspline_basis_derivs(t, k, x, order)
    % BSPLINE_BASIS_DERIVS Basis functions and derivatives of a B-spline.
    %   out = ricemath.interp.bspline_basis_derivs(t, k, x, order)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     t    real vector, knots, not decreasing; n coefficients need n + k + 1 knots.
    %     k    degree, a whole number from 0 to 7.
    %     x    real scalar, the point (inside the knots).
    %     order  highest derivative order.
    %
    %   Result: struct with values ((order+1)-by-(k+1), row r holds the derivative of order r) and span.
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
        [out, err] = ricemath_interp_call('bspline_basis_derivs', t, k, x, order);
    else
        out = ricemath_interp_call('bspline_basis_derivs', t, k, x, order);
    end
end
