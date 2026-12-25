function [out, err] = fd_weights_all_orders(x0, nodes, order)
    % FD_WEIGHTS_ALL_ORDERS Finite-difference weights of all orders.
    %   out = ricemath.interp.fd_weights_all_orders(x0, nodes, order)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     x0   real scalar, the point.
    %     nodes  real vector, the nodes.
    %     order  highest derivative order, a whole number from 0.
    %
    %   Result: matrix, (order+1)-by-numel(nodes); row m holds the weights of order m.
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
        [out, err] = ricemath_interp_call('fd_weights_all_orders', x0, nodes, order);
    else
        out = ricemath_interp_call('fd_weights_all_orders', x0, nodes, order);
    end
end
