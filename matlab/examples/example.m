% Example calls through the MATLAB/Octave MEX binding.
% Copyright (c) 2026 Kevin J. Rice
x = [0 1 2 4];
y = [0 2 1 5];
d = ricemath.interp.cubic_spline_slopes(x, y, 0, 0, 0);
fprintf('spline slopes: %.12g %.12g %.12g %.12g\n', d);
r = ricemath.interp.cubic_eval(x, y, d, 3);
fprintf('cubic value, d1, d2: %.12g %.12g %.12g\n', ...
        r.value, r.first_derivative, r.second_derivative);
d = ricemath.interp.pchip_slopes(single(x), single(y));
fprintf('pchip single slopes: %.12g %.12g %.12g %.12g\n', d);
v = ricemath.interp.linear_values_sorted(x, y, [1 3 4]);
fprintf('linear values: %.12g %.12g %.12g\n', v);
r = ricemath.interp.bilinear([0 2], [0 3], [0 9; -2 7], 0.5, 1.5);
fprintf('bilinear value, dx, dy: %.12g %.12g %.12g\n', r.value, r.dz_dx, r.dz_dy);
[~, err] = ricemath.interp.linear_eval(x, y, -1);
fprintf('outside: code=%.12g %s\n', err.code, err.kind_name);
