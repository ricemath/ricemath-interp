function [out, err] = aaa_fit(z, f, tolerance, max_degree)
    % AAA_FIT AAA rational approximation: fit.
    %   out = ricemath.interp.aaa_fit(z, f, tolerance, max_degree)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     z    real vector, sample points (all different).
    %     f    real vector, values at z.
    %     tolerance  relative error to reach, above 0.
    %     max_degree  most support points, 1 to 60.
    %
    %   Result: column vector fit, 3*m values (support points, values, weights).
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
        [out, err] = ricemath_interp_call('aaa_fit', z, f, tolerance, max_degree);
    else
        out = ricemath_interp_call('aaa_fit', z, f, tolerance, max_degree);
    end
end
