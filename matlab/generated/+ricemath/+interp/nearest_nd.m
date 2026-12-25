function [out, err] = nearest_nd(axes, axis_len, z, p, outside)
    % NEAREST_ND Value of the nearest grid knot.
    %   out = ricemath.interp.nearest_nd(axes, axis_len, z, p, outside)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     axes  real vector, all axes one after the other.
    %     axis_len  real vector, the length of each axis (1 to 8 axes).
    %     z    real vector, values, row-major, last axis fastest.
    %     p    real vector, the query point (dim or ndim values).
    %     outside  0 error, 1 edge value, 2 extend.
    %
    %   Result: the value of the nearest knot.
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
        [out, err] = ricemath_interp_call('nearest_nd', axes, axis_len, z, p, outside);
    else
        out = ricemath_interp_call('nearest_nd', axes, axis_len, z, p, outside);
    end
end
