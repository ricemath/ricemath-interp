function [out, err] = bilinear(x, y, z, px, py, extrapolate)
    % BILINEAR Evaluate a bilinear grid interpolant.
    %   out = ricemath.interp.bilinear(x, y, z, px, py)
    %   out = ricemath.interp.bilinear(x, y, z, px, py, extrapolate)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     x    real vector, strictly increasing grid (unit of the abscissa).
    %     y    real vector, values at x (same length as x; for a grid: second axis).
    %     z    real matrix, numel(x)-by-numel(y), z(i,j) at (x(i), y(j)).
    %     px   real array, first query coordinate (unit of x).
    %     py   real array, second query coordinate (unit of y); size of px or scalar.
    %     extrapolate  0 (default): error outside the grid; 1: evaluate the end piece.
    %
    %   Outputs: value, dz_dx, dz_dy. Result: struct, size of px.
    %
    %   Errors: identifier ricemath:interp:<kind>, kind one of:
    %     too_few_points, not_increasing, not_finite, length_mismatch,
    %     buffer_too_short, invalid_input, outside_grid, out_of_range, null_pointer,
    %     panic, unknown_error
    %   [out, err] returns [] and C error details on failure; err is [] on success.
    %   One output throws with the Rust Display message.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if nargin < 6
        extrapolate = 0;
    end
    if numel(z) == numel(x) * numel(y) && ~isequal(size(z), [numel(x), numel(y)])
        error('ricemath:interp:length_mismatch', 'z must be numel(x)-by-numel(y)');
    end
    z = z.';
    if nargout > 1
        [out, err] = ricemath_interp_call('bilinear', x, y, z, px, py, extrapolate);
    else
        out = ricemath_interp_call('bilinear', x, y, z, px, py, extrapolate);
    end
end
