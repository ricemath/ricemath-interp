function [out, err] = smoothing_spline_sse(x, y, target, w)
    % SMOOTHING_SPLINE_SSE Smoothing spline with a given weighted squared error.
    %   out = ricemath.interp.smoothing_spline_sse(x, y, target)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     x    real vector, abscissae, strictly increasing.
    %     y    real vector, noisy values at x.
    %     target  the weighted squared error to reach.
    %     w    real vector of weights, or [] (default) for unit weights.
    %
    %   Result: struct with fit, slopes, lambda, edf and sse.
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
        w = [];
    end
    if nargout > 1
        [out, err] = ricemath_interp_call('smoothing_spline_sse', x, y, w, target);
    else
        out = ricemath_interp_call('smoothing_spline_sse', x, y, w, target);
    end
end
