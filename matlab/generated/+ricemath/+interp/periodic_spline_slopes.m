function [out, err] = periodic_spline_slopes(x, y)
    % PERIODIC_SPLINE_SLOPES Compute periodic spline slopes.
    %   out = ricemath.interp.periodic_spline_slopes(x, y)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     x    real vector, strictly increasing grid (unit of the abscissa).
    %     y    real vector, values at x (same length as x; for a grid: second axis).
    %
    %   Outputs: slopes. Result: column vector, numel(x) elements.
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
        [out, err] = ricemath_interp_call('periodic_spline_slopes', x, y);
    else
        out = ricemath_interp_call('periodic_spline_slopes', x, y);
    end
end
