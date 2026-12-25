function [out, err] = floater_hormann_weights(x, d)
    % FLOATER_HORMANN_WEIGHTS Weights of a Floater-Hormann rational interpolant.
    %   out = ricemath.interp.floater_hormann_weights(x, d)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     x    real vector, abscissae, strictly increasing.
    %     d    blending degree, a whole number from 0 to numel(x)-1.
    %
    %   Result: column vector of numel(x) weights.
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
        [out, err] = ricemath_interp_call('floater_hormann_weights', x, d);
    else
        out = ricemath_interp_call('floater_hormann_weights', x, d);
    end
end
