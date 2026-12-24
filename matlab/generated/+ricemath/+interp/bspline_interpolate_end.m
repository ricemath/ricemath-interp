function [out, err] = bspline_interpolate_end(x, y, k, end, left, right)
    % BSPLINE_INTERPOLATE_END Interpolating spline with an end rule.
    %   out = ricemath.interp.bspline_interpolate_end(x, y, k)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     x    real vector, abscissae, strictly increasing.
    %     y    real vector, values at x.
    %     k    degree, a whole number from 0 to 7.
    %     end  0 not-a-knot (default), 1 natural, 2 clamped (odd k).
    %     left, right  (k-1)/2 end derivatives for end 2; [] otherwise.
    %
    %   Result: struct with knots t and coefficients c.
    %
    %   Errors: identifier ricemath:interp:<kind>, kind one of:
    %     too_few_points, not_increasing, not_finite, length_mismatch,
    %     buffer_too_short, invalid_input, outside_grid, out_of_range, null_pointer,
    %     panic, unknown_error
    %   [out, err] returns [] and C error details on failure; err is [] on success.
    %   One output throws with the Rust Display message.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargin < 4
        end = 0;
    end
    if nargin < 5
        left = [];
    end
    if nargin < 6
        right = [];
    end
    if nargout > 1
        [out, err] = ricemath_interp_call('bspline_interpolate_end', x, y, k, end, left, right);
    else
        out = ricemath_interp_call('bspline_interpolate_end', x, y, k, end, left, right);
    end
end
