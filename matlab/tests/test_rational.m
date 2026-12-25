% TEST_RATIONAL Floater-Hormann functions.
% Checks the exact cubic (1e-11, derivative 1e-9), single precision and invalid input.
% Copyright (c) 2026 Kevin J. Rice
%!test
%! x = [0.0 0.3 0.5 1.1 1.4 2.0 2.7];
%! y = 1 - 2 * x + 0.5 * x .^ 2 - x .^ 3;
%! w = ricemath.interp.floater_hormann_weights(x, 3);
%! assert(numel(w), 7);
%! for t = [0.1 0.77 1.25 1.9 2.4]
%!   p = 1 - 2 * t + 0.5 * t ^ 2 - t ^ 3;
%!   dp = -2 + t - 3 * t ^ 2;
%!   assert(abs(ricemath.interp.barycentric_rational_eval(x, y, w, t) - p) < 1e-11);
%!   assert(abs(ricemath.interp.barycentric_rational_derivative(x, y, w, t) - dp) < 1e-9);
%!   assert(abs(ricemath.interp.floater_hormann(x, y, 3, t) - p) < 1e-11);
%! end
%!test
%! x = single([0.0 0.3 0.5 1.1 1.4 2.0 2.7]);
%! y = 1 - 2 * x + 0.5 * x .^ 2 - x .^ 3;
%! got = ricemath.interp.floater_hormann(x, y, 3, single(1.25));
%! assert(abs(double(got) - (1 - 2.5 + 0.78125 - 1.953125)) < 1e-3);
%!error <outside> ricemath.interp.floater_hormann([0 1 2 3], [1 2 3 4], 1, 9);
%!error <invalid> ricemath.interp.floater_hormann_weights([0 1 2], 7);
%!test
%! v = ricemath.interp.floater_hormann([0 1 2 3], [0 1 4 9], 3, 4, 1);
%! assert(abs(v - 16) < 1e-9);
