function [out, err] = bicubic_slopes(x, y, z)
    % BICUBIC_SLOPES Compute bicubic grid slopes.
    %   out = ricemath.interp.bicubic_slopes(x, y, z)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     x    real vector, strictly increasing grid (unit of the abscissa).
    %     y    real vector, values at x (same length as x; for a grid: second axis).
    %     z    real matrix, numel(x)-by-numel(y), z(i,j) at (x(i), y(j)).
    %
    %   Outputs: slopes. Result: column vector of row-major zx, zy, zxy blocks.
    %
    %   Errors: identifier ricemath:interp:<kind>, kind one of:
    %     too_few_points, not_increasing, not_finite, length_mismatch,
    %     buffer_too_short, invalid_input, outside_grid, out_of_range, null_pointer,
    %     panic, unknown_error
    %   [out, err] returns [] and C error details on failure; err is [] on success.
    %   One output throws with the Rust Display message.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    if numel(z) == numel(x) * numel(y) && ~isequal(size(z), [numel(x), numel(y)])
        error('ricemath:interp:length_mismatch', 'z must be numel(x)-by-numel(y)');
    end
    z = z.';
    if nargout > 1
        [out, err] = ricemath_interp_call('bicubic_slopes', x, y, z);
    else
        out = ricemath_interp_call('bicubic_slopes', x, y, z);
    end
end
