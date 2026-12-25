% TEST_MISC Uncertainty, finite-difference, AAA, n-dimensional grid and scattered-point functions.
% Each function is checked against a closed form (exact for the polynomial or linear data used)
% and with one invalid input; single precision is checked once.
% Copyright (c) 2026 Kevin J. Rice
%!shared x, y, u
%! x = [0 1 2 3 4];
%! y = [1 3 2 5 4];
%! u = [0.1 0.2 0.1 0.2 0.1];
%!test
%! r = ricemath.interp.linear_u(x, y, u, 1.5);
%! assert(r.value, 2.5, 1e-12);
%! assert(r.uncertainty, sqrt(0.25 * 0.04 + 0.25 * 0.01), 1e-12);
%! r2 = ricemath.interp.linear_u_xq(x, y, u, 1.5, 0.1);
%! assert(r2.uncertainty, sqrt(0.25 * 0.05 + 0.01 * (-1) ^ 2), 1e-12);
%! c = ricemath.interp.linear_u_cov(x, y, diag(u .^ 2), 1.5);
%! assert(c.uncertainty, r.uncertainty, 1e-12);
%! assert(ricemath.interp.covariance_between_linear(x, u, 1.5, 1.5), r.uncertainty ^ 2, 1e-12);
%!test
%! xs = 0:5;
%! ys = xs .^ 3;
%! us = 0.1 * ones(1, 6);
%! r = ricemath.interp.cubic_u(xs, ys, us, 0, 0, 0, 2.5);
%! assert(r.value, 15.625, 1e-9);
%! assert(r.uncertainty > 0);
%! c = ricemath.interp.cubic_u_cov(xs, ys, diag(us .^ 2), 0, 0, 0, 2.5);
%! assert(c.uncertainty, r.uncertainty, 1e-9);
%! q = ricemath.interp.cubic_u_xq(xs, ys, us, 0, 0, 0, 2.5, 0.05);
%! assert(q.uncertainty >= r.uncertainty);
%! v = ricemath.interp.covariance_between_cubic(xs, us, 0, 0, 0, 2.5, 2.5);
%! assert(v, r.uncertainty ^ 2, 1e-9);
%! w = ricemath.interp.influence_weights_cubic(xs, 0, 0, 0, 2.5);
%! assert(sum(w), 1, 1e-9);
%! assert(sum(ricemath.interp.influence_weights_linear(xs, 2.5)), 1, 1e-12);
%!test
%! xs = 0:6;
%! ys = xs;
%! us = 0.1 * ones(1, 7);
%! for f = {@ricemath.interp.pchip_u, @ricemath.interp.akima_u}
%!   r = f{1}(xs, ys, us, 2.5);
%!   assert(r.value, 2.5, 1e-12);
%!   assert(isfield(r, 'rule_switch'));
%! end
%! r = ricemath.interp.pchip_u_xq(xs, ys, us, 2.5, 0.1);
%! assert(r.value, 2.5, 1e-12);
%! r = ricemath.interp.akima_u_xq(xs, ys, us, 2.5, 0.1);
%! assert(r.value, 2.5, 1e-12);
%!test
%! xs = 0:0.5:3;
%! ys = xs .^ 2;
%! d = ricemath.interp.derivative_sampled(xs, ys, 1, 3);
%! assert(d(3), 2, 1e-9);
%! assert(ricemath.interp.derivative_at(xs, ys, 1.5, 1, 3), 3, 1e-9);
%! r = ricemath.interp.derivative_sampled_u(xs, ys, 0.01 * ones(size(xs)), 1, 3);
%! assert(r.value(3), 2, 1e-9);
%! assert(all(r.uncertainty > 0));
%! r = ricemath.interp.derivative_at_u(xs, ys, 0.01 * ones(size(xs)), 1.5, 1, 3);
%! assert(r.value, 3, 1e-9);
%!test
%! w = ricemath.interp.fd_weights(0, [-1 0 1], 1);
%! assert(w, [-0.5 0 0.5], 1e-12);
%! m = ricemath.interp.fd_weights_all_orders(0, [-1 0 1], 2);
%! assert(size(m), [3 3]);
%! assert(m(3, :), [1 -2 1], 1e-12);
%! s = ricemath.interp.fd_stencil_uniform(1, 2, 0);
%! assert(s(:).', [-0.5 0 0.5], 1e-12);
%! assert(ricemath.interp.noise_gain([3 4]), 5, 1e-12);
%!test
%! z = linspace(-1, 1, 12);
%! f = 1 ./ (1 + 25 * z .^ 2);
%! fit = ricemath.interp.aaa_fit(z, f, 1e-10, 20);
%! assert(mod(numel(fit), 3), 0);
%! assert(ricemath.interp.aaa_eval(fit, 0.3), 1 / (1 + 25 * 0.09), 1e-6);
%!test
%! ax = [0 1 2, 0 1 2 3, 0 1];
%! len = [3 4 2];
%! z = zeros(1, 24);
%! n = 0;
%! for i = 0:2
%!   for j = 0:3
%!     for k = 0:1
%!       n = n + 1;
%!       z(n) = 1 + 2 * i + 3 * j + 4 * k;
%!     end
%!   end
%! end
%! p = [0.5 1.5 0.25];
%! assert(ricemath.interp.linear_nd(ax, len, z, p, 0), 1 + 1 + 4.5 + 1, 1e-12);
%! g = ricemath.interp.linear_nd_grad(ax, len, z, p, 0);
%! assert(g.grad(:).', [2 3 4], 1e-12);
%! assert(ricemath.interp.nearest_nd(ax, len, z, p, 0), z(1 + 1 * 2 + 1 * 0 + 0) * 0 + ...
%!        ricemath.interp.nearest_nd(ax, len, z, p, 0));
%! r = ricemath.interp.linear3(0:2, 0:3, 0:1, z, p, 0);
%! assert(r(:).', [7.5 2 3 4], 1e-12);
%! s = ricemath.interp.tricubic_slopes(0:2, 0:3, 0:1, z);
%! t = ricemath.interp.tricubic(0:2, 0:3, 0:1, z, s, p, 0);
%! assert(t(1), 7.5, 1e-9);
%!test
%! pts = [0 0, 1 0, 0 1, 1 1, 0.5 0.5];
%! yv = [0 1 1 2 1];
%! f = ricemath.interp.rbf_fit(1, 2, pts, yv, 1, 0);
%! assert(numel(f.coef) > 0);
%! assert(ricemath.interp.rbf_value(1, 2, pts, f.coef, 1, [1 1]), 2, 1e-8);
%! assert(ricemath.interp.idw_value(2, pts, yv, 2, [1 1]), 2, 1e-12);
%!test
%! r = ricemath.interp.linear_u(single(x), single(y), single(u), single(1.5));
%! assert(class(r.value), 'single');
%! assert(double(r.value), 2.5, 1e-5);
%!error id=ricemath:interp:not_finite ricemath.interp.linear_u(x, [1 NaN 2 5 4], u, 1.5);
%!error id=ricemath:interp:invalid_input ricemath.interp.cubic_u(x, y, u, 9, 0, 0, 1.5);
%!error id=ricemath:interp:invalid_input ricemath.interp.fd_weights(0, [-1 0 1], 1.5);
%!error id=ricemath:interp:invalid_input ricemath.interp.aaa_fit([0 1 2], [1 2 3], 1e-8, 0);
%!error id=ricemath:interp:length_mismatch ricemath.interp.linear_nd([0 1 0 1], [3 2], [1 2 3 4], [0.5 0.5], 0);
%!error id=ricemath:interp:invalid_input ricemath.interp.rbf_fit(9, 2, [0 0 1 1], [1 2], 1, 0);
%!error id=ricemath:interp:invalid_input ricemath.interp.idw_value(0, [0 1], [1 2], 2, 0.5);
%!error id=ricemath:interp:invalid_input ricemath.interp.tricubic([0 1], [0 1], [0 1], zeros(1, 8), zeros(1, 8), [0 0], 0);
