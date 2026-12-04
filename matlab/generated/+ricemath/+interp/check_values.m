function out = check_values(v)
    % CHECK_VALUES Check that all values are finite.
    %   out = ricemath.interp.check_values(v)
    %
    %   Inputs (real, double or single; single calls the f32 export)
    %     v    real vector of values.
    %
    %   Outputs: logical true. Throws when a value is not finite; returns true otherwise.
    %
    %   Errors: identifier ricemath:interp:<kind>, kind one of:
    %     too_few_points, not_increasing, not_finite, length_mismatch,
    %     buffer_too_short, invalid_input, outside_grid, out_of_range, null_pointer,
    %     panic, unknown_error
    %   The message holds the detail text of the C library.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    out = logical(ricemath_interp_call('check_values', v));
end
