function [out, err] = fd_stencil_uniform(order, accuracy, kind)
    % FD_STENCIL_UNIFORM Weights of a standard stencil on spacing 1.
    %   out = ricemath.interp.fd_stencil_uniform(order, accuracy, kind)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     order  derivative order, a whole number from 1.
    %     accuracy  accuracy order, a whole number from 1.
    %     kind  0 central, 1 forward, 2 backward.
    %
    %   Result: column vector of weights.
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
        [out, err] = ricemath_interp_call('fd_stencil_uniform', order, accuracy, kind);
    else
        out = ricemath_interp_call('fd_stencil_uniform', order, accuracy, kind);
    end
end
