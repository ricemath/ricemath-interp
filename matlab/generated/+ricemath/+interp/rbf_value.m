function [out, err] = rbf_value(kernel, dim, pts, coef, shape, p)
    % RBF_VALUE Radial basis function value.
    %   out = ricemath.interp.rbf_value(kernel, dim, pts, coef, shape, p)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     kernel  0 thin-plate, 1 cubic, 2 Gaussian, 3 multiquadric.
    %     dim  number of coordinates, 1 to 3.
    %     pts  real vector, n*dim coordinates, point by point.
    %     coef  real vector from rbf_fit.
    %     shape  shape parameter of the kernel.
    %     p    real vector, the query point (dim or ndim values).
    %
    %   Result: the value at p.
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
        [out, err] = ricemath_interp_call('rbf_value', kernel, dim, pts, coef, shape, p);
    else
        out = ricemath_interp_call('rbf_value', kernel, dim, pts, coef, shape, p);
    end
end
