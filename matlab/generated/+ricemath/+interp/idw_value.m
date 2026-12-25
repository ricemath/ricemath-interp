function [out, err] = idw_value(dim, pts, y, power, p)
    % IDW_VALUE Inverse-distance weighting.
    %   out = ricemath.interp.idw_value(dim, pts, y, power, p)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     dim  number of coordinates, 1 to 3.
    %     pts  real vector, n*dim coordinates, point by point.
    %     y    real vector, one value for each point.
    %     power  whole number from 1.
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
        [out, err] = ricemath_interp_call('idw_value', dim, pts, y, power, p);
    else
        out = ricemath_interp_call('idw_value', dim, pts, y, power, p);
    end
end
