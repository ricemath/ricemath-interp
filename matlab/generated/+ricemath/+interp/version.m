function v = version()
    % VERSION Version of the C library.
    %   v = ricemath.interp.version()
    %
    %   Copyright (c) 2026 Kevin J. Rice
    v = ricemath_interp_call('version');
end
