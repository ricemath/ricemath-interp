function [out, err] = aaa_eval(fit, x)
    % AAA_EVAL AAA rational approximation: value.
    %   out = ricemath.interp.aaa_eval(fit, x)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     fit  real vector from aaa_fit.
    %     x    real scalar, the point.
    %
    %   Result: the value at x.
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
        [out, err] = ricemath_interp_call('aaa_eval', fit, x);
    else
        out = ricemath_interp_call('aaa_eval', fit, x);
    end
end
