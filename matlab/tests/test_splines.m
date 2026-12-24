% TEST_SPLINES Replay tests/bspline_data and tests/smoothing_data; invalid inputs; single precision.
% Copyright (c) 2026 Kevin J. Rice
%!function rows = spline_rows(file, kind)
%!  lines = strsplit(fileread(fullfile(pwd, 'tests', file)), "\n");
%!  rows = {};
%!  for i = 1:numel(lines)
%!    if ~isempty(lines{i}) && lines{i}(1) ~= '#'
%!      f = strsplit(lines{i}, "\t", 'CollapseDelimiters', false);
%!      if strcmp(f{1}, kind)
%!        rows{end + 1} = f; %#ok<AGROW>
%!      end
%!    end
%!  end
%!endfunction
%!function v = spline_list(s)
%!  if isempty(s)
%!    v = [];
%!  else
%!    v = str2double(strsplit(s, ';'));
%!  end
%!endfunction
%!test
%! eps0 = 2.220446049250313e-16;
%! r = spline_rows('bspline_data/bspline.tsv', 'value');
%! for i = 1:numel(r)
%!   f = r{i}; c = spline_list(f{4}); ord = str2double(f{6});
%!   got = ricemath.interp.bspline_derivative(spline_list(f{3}), c, str2double(f{2}), ...
%!                                            str2double(f{5}), ord);
%!   assert(abs(got - str2double(f{7})) <= 256 * eps0 * max([max(abs(c)) * 16^ord, 1]));
%! end
%! r = spline_rows('bspline_data/bspline.tsv', 'integral');
%! for i = 1:numel(r)
%!   f = r{i}; c = spline_list(f{4}); ab = spline_list(f{5});
%!   got = ricemath.interp.bspline_integral(spline_list(f{3}), c, str2double(f{2}), ab(1), ab(2));
%!   assert(abs(got - str2double(f{7})) <= 256 * eps0 * max([max(abs(c)), 1]));
%! end
%!test
%! eps0 = 2.220446049250313e-16;
%! r = spline_rows('smoothing_data/smoothing.tsv', 'lam');
%! for i = 1:numel(r)
%!   f = r{i}; x = spline_list(f{3}); y = spline_list(f{4}); w = spline_list(f{5});
%!   s = ricemath.interp.smoothing_spline_lambda(x, y, str2double(f{6}), w);
%!   want = spline_list(f{7});
%!   assert(max(abs(s.fit(:).' - want)) <= 4096 * eps0 * max([max(abs(y)), 1]));
%!   assert(abs(s.edf - str2double(f{8})) <= 4096 * eps0 * max([numel(x), 1]));
%! end
%!test
%! fit = ricemath.interp.bspline_interpolate(0:4, [1 3 2 5 4], 3);
%! assert(ricemath.interp.bspline_value(fit.t, fit.c, 3, 2), 2, 1e-12);
%! assert(ricemath.interp.bspline_value([0 0 1 1], [0 1], 1, 0.25), 0.25);
%! s = ricemath.interp.bspline_value(single([0 0 1 1]), single([0 1]), 1, single(0.25));
%! assert(class(s), 'single'); assert(s, single(0.25));
%! g = ricemath.interp.smoothing_spline_gcv(0:4, [1 3 2 5 4]);
%! assert(numel(g.fit), 5);
%!error <outside the grid> ricemath.interp.bspline_value([0 0 1 1], [0 1], 1, 5)
%!error <invalid input> ricemath.interp.bspline_value([0 0 1 1], [0 1], 9, 0.5)
%!error <invalid input> ricemath.interp.smoothing_spline_lambda(0:2, [1 2 3], -1)
