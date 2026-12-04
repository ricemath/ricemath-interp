function out = check_grid(x, min_points)
    % CHECK_GRID Check a grid.
    %   out = ricemath.interp.check_grid(x, min_points)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     x    real vector, strictly increasing grid (unit of the abscissa).
    %     min_points  real scalar, least number of points (count).
    %
    %   Outputs: logical true. Throws when the grid is not valid; returns true otherwise.
    %
    %   Errors: identifier ricemath:interp:<kind>, kind one of:
    %     too_few_points, not_increasing, not_finite, length_mismatch,
    %     buffer_too_short, invalid_input, outside_grid, out_of_range, null_pointer,
    %     panic, unknown_error
    %   The message holds the detail text of the C library.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = logical(ricemath_interp_call('check_grid', x, min_points));
end
