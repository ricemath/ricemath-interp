function [out, err] = covariance_between_linear(x, u_y, xq1, xq2)
    % COVARIANCE_BETWEEN_LINEAR Covariance of linear values at two points.
    %   out = ricemath.interp.covariance_between_linear(x, u_y, xq1, xq2)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     x    real vector, abscissae, strictly increasing.
    %     u_y  real vector, standard uncertainty of each value of y (not negative).
    %     xq1  real scalar, first query point.
    %     xq2  real scalar, second.
    %
    %   Result: the covariance.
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
        [out, err] = ricemath_interp_call('covariance_between_linear', x, u_y, xq1, xq2);
    else
        out = ricemath_interp_call('covariance_between_linear', x, u_y, xq1, xq2);
    end
end
