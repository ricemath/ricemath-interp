function [out, err] = noise_gain(weights)
    % NOISE_GAIN Noise gain of a weight table.
    %   out = ricemath.interp.noise_gain(weights)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     weights  real vector.
    %
    %   Result: sqrt(sum(weights.^2)).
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
        [out, err] = ricemath_interp_call('noise_gain', weights);
    else
        out = ricemath_interp_call('noise_gain', weights);
    end
end
