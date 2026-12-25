function [out, err] = influence_weights_cubic(x, kind, left, right, xq)
    % INFLUENCE_WEIGHTS_CUBIC Weights of the table values for the cubic spline.
    %   out = ricemath.interp.influence_weights_cubic(x, kind, left, right, xq)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     x    real vector, abscissae, strictly increasing.
    %     kind  end rule: 0 not-a-knot, 1 natural, 2 clamped, 3 second derivative.
    %     left  slope or second derivative at the left end (kind 2 or 3).
    %     right  slope or second derivative at the right end (kind 2 or 3).
    %     xq   real scalar, the query point (inside the grid).
    %
    %   Result: column vector, numel(x) weights.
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
        [out, err] = ricemath_interp_call('influence_weights_cubic', x, kind, left, right, xq);
    else
        out = ricemath_interp_call('influence_weights_cubic', x, kind, left, right, xq);
    end
end
