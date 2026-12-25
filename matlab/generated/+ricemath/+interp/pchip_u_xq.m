function [out, err] = pchip_u_xq(x, y, u_y, xq, u_xq)
    % PCHIP_U_XQ PCHIP, uncertainty of the table and of xq.
    %   out = ricemath.interp.pchip_u_xq(x, y, u_y, xq, u_xq)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     x    real vector, abscissae, strictly increasing.
    %     y    real vector, values at x.
    %     u_y  real vector, standard uncertainty of each value of y (not negative).
    %     xq   real scalar, the query point (inside the grid).
    %     u_xq  real scalar, standard uncertainty of xq.
    %
    %   Result: struct with value, uncertainty and rule_switch (1 when the slope rule switches).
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
        [out, err] = ricemath_interp_call('pchip_u_xq', x, y, u_y, xq, u_xq);
    else
        out = ricemath_interp_call('pchip_u_xq', x, y, u_y, xq, u_xq);
    end
end
