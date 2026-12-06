function test_errors()
    % TEST_ERRORS Both public output forms preserve C error details and Display text.
    %   Copyright (c) 2026 Kevin J. Rice
    disp('run test(''test_errors'')');
end

%!test
%! cases = {
%!   'check_grid', {[], 2}, 257, 'too_few_points', ...
%!   'grid x has 0 points, needs at least 2', struct('expected', uint64(2), 'found', uint64(0));
%!   'check_grid', {[0 0], 2}, 258, 'not_increasing', ...
%!   'grid x is not strictly increasing at index 1', struct('index', uint64(1));
%!   'check_values', {[NaN]}, 259, 'not_finite', ...
%!   'y[0] is not finite', struct('index', uint64(0));
%!   'linear_eval', {[0 1], [0], 0}, 260, 'length_mismatch', ...
%!   'y has length 1, expected 2', struct('expected', uint64(2), 'found', uint64(1));
%!   'linear_eval', {[0 1], [0 1], NaN}, 518, 'invalid_input', ...
%!   'invalid input t: must be finite', struct();
%!   'linear_eval', {[0 1], [0 1], 2}, 7, 'outside_grid', ...
%!   'the point is outside the grid', struct();
%!   'linear_eval', {[0 realmin], [0 realmax], 0}, 8, 'out_of_range', ...
%!   'value is out of the range of the float type', struct()
%! };
%! for k = 1:rows(cases)
%!   fn = ['ricemath.interp.' cases{k, 1}]; args = cases{k, 2};
%!   [r, err] = feval(fn, args{:});
%!   assert(isempty(r)); assert(err.status, cases{k, 3});
%!   assert(err.kind_name, cases{k, 4}); assert(err.message, cases{k, 5});
%!   fields = fieldnames(cases{k, 6});
%!   for j = 1:numel(fields)
%!     assert(err.(fields{j}), cases{k, 6}.(fields{j}));
%!   end
%!   caught = false;
%!   try
%!     r = feval(fn, args{:});
%!   catch failure
%!     caught = true;
%!     assert(failure.identifier, ['ricemath:interp:' err.kind_name]);
%!     assert(failure.message, err.message);
%!   end
%!   assert(caught);
%! end
%!test
%! [r, err] = ricemath.interp.linear_eval(single([0 1]), single([0 1]), single(0.5));
%! assert(isempty(err)); assert(isa(r.value, 'single'));
%! [r, err] = ricemath.interp.version();
%! assert(ischar(r)); assert(isempty(err));

%!test
%! [r, err] = ricemath.interp.linear_eval([0 1], [0 1], [0.25 NaN 0.75]);
%! assert(isempty(r)); assert(err.field, 't'); assert(err.reason, 'must be finite');
%! [r, err] = ricemath_interp_mex('linear_eval', false, [0 1], [0 1], 2, 0);
%! assert(isempty(r)); assert(err.status, 7); assert(err.message, 'the point is outside the grid');
%! caught = false;
%! try
%!   r = ricemath_interp_mex('linear_eval', false, [0 1], [0 1], 2, 0);
%! catch failure
%!   caught = true; assert(failure.identifier, 'ricemath:interp:outside_grid');
%! end
%! assert(caught);
%! [r, err] = ricemath.interp.cubic_spline_slopes([0 1], [0 1], 1.5, 0, 0);
%! assert(isempty(r)); assert(err.status, 1030); assert(err.code, 1030);
%! assert(err.field, 'end'); assert(err.reason, 'kind must be 0 to 3');
