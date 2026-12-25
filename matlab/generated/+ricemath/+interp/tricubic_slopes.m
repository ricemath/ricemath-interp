function [out, err] = tricubic_slopes(x, y, w, z)
    % TRICUBIC_SLOPES Slopes for tricubic interpolation.
    %   out = ricemath.interp.tricubic_slopes(x, y, w, z)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     x, y, w  real vectors, the three axes (strictly increasing).
    %     z    real vector, values, row-major, last axis fastest.
    %
    %   Result: column vector of slopes; pass it to tricubic.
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
        [out, err] = ricemath_interp_call('tricubic_slopes', x, y, w, z);
    else
        out = ricemath_interp_call('tricubic_slopes', x, y, w, z);
    end
end
