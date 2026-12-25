function [out, err] = tricubic(x, y, w, z, slopes, p, outside)
    % TRICUBIC Tricubic interpolation.
    %   out = ricemath.interp.tricubic(x, y, w, z, slopes, p, outside)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     x, y, w  real vectors, the three axes (strictly increasing).
    %     z    real vector, values, row-major, last axis fastest.
    %     slopes  real vector from tricubic_slopes.
    %     p    real vector, 3 values.
    %     outside  0 error, 1 edge value, 2 extend.
    %
    %   Result: column vector [value; d/dx; d/dy; d/dw].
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
        [out, err] = ricemath_interp_call('tricubic', x, y, w, z, slopes, p, outside);
    else
        out = ricemath_interp_call('tricubic', x, y, w, z, slopes, p, outside);
    end
end
