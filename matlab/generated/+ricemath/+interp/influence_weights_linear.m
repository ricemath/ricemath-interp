function [out, err] = influence_weights_linear(x, xq)
    % INFLUENCE_WEIGHTS_LINEAR Weights of the table values for linear interpolation.
    %   out = ricemath.interp.influence_weights_linear(x, xq)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     x    real vector, abscissae, strictly increasing.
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
        [out, err] = ricemath_interp_call('influence_weights_linear', x, xq);
    else
        out = ricemath_interp_call('influence_weights_linear', x, xq);
    end
end
