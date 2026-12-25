function [out, err] = linear_u_cov(x, y, cov, xq)
    % LINEAR_U_COV Linear interpolation with a covariance matrix.
    %   out = ricemath.interp.linear_u_cov(x, y, cov, xq)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     x    real vector, abscissae, strictly increasing.
    %     y    real vector, values at x.
    %     cov  real vector or matrix, covariance of y, numel(x)-by-numel(x).
    %     xq   real scalar, the query point (inside the grid).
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
        [out, err] = ricemath_interp_call('linear_u_cov', x, y, cov, xq);
    else
        out = ricemath_interp_call('linear_u_cov', x, y, cov, xq);
    end
end
