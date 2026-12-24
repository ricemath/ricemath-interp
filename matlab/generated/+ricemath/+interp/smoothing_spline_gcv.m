function [out, err] = smoothing_spline_gcv(x, y, w)
    % SMOOTHING_SPLINE_GCV Smoothing spline, penalty by cross-validation.
    %   out = ricemath.interp.smoothing_spline_gcv(x, y)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     x    real vector, abscissae, strictly increasing.
    %     y    real vector, noisy values at x.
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
    if nargin < 3
        w = [];
    end
    if nargout > 1
        [out, err] = ricemath_interp_call('smoothing_spline_gcv', x, y, w, 0);
    else
        out = ricemath_interp_call('smoothing_spline_gcv', x, y, w, 0);
    end
end
