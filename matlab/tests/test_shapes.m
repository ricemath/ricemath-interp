function test_shapes()
    % TEST_SHAPES Slice and buffer tests, including exact native Rust bits.
    %   Expected bits come from one fixture_results Rust run, supplied by the gate.
    %   Copyright (c) 2026 Kevin J. Rice
    disp('run test(''test_shapes'')');
end

%!function v = unpack_bits(text)
%!  parts = strsplit(text, ','); v = zeros(1, numel(parts));
%!  for k = 1:numel(parts)
%!    h = parts{k};
%!    v(k) = typecast(bitor(bitshift(uint64(hex2dec(h(1:8))), 32), ...
%!                         uint64(hex2dec(h(9:16)))), 'double');
%!  end
%!endfunction
%!function exact(a, b, precision)
%!  if strcmp(precision, 'f32')
%!    assert(isa(a, 'single'));
%!    assert(typecast(a(:).', 'uint32'), typecast(single(b(:).'), 'uint32'));
%!  else
%!    assert(typecast(a(:).', 'uint64'), typecast(b(:).', 'uint64'));
%!  end
%!endfunction
%!test
%! names = {'akima_slopes', 'makima_slopes', 'pchip_slopes', ...
%!          'periodic_spline_slopes', 'cubic_spline_slopes', 'bicubic_slopes', ...
%!          'bicubic', 'bilinear', 'find_interval', ...
%!          'linear_values_sorted', 'cubic_values_sorted'};
%! seen = false(2, numel(names));
%! lines = strsplit(fileread(getenv('RICEMATH_INTERP_RESULTS')), "\n");
%! for k = 1:numel(lines)
%!   f = strsplit(lines{k}, "\t");
%!   if numel(f) < 9 || ~strcmp(f{1}, 'C') || ~strcmp(f{8}, '0'), continue; end
%!   j = find(strcmp(f{5}, names));
%!   if isempty(j), continue; end
%!   precision = f{2}; row = 1 + strcmp(precision, 'f32');
%!   if seen(row, j), continue; end
%!   a = unpack_bits(f{7}); want = unpack_bits(f{9});
%!   if row == 2, a = single(a); end
%!   name = f{5}; rule = str2double(f{6});
%!   if any(strcmp(name, {'bicubic_slopes', 'bicubic', 'bilinear'}))
%!     if strcmp(name, 'bicubic_slopes'), offset = 0; else, offset = 2; end
%!     n = double(a(offset + 1)); m = double(a(offset + 2));
%!     x = a(offset + 3:offset + 2 + n); y = a(offset + 3 + n:offset + 2 + n + m);
%!     tail = offset + 2 + n + m;
%!     z = reshape(a(tail + 1:tail + n * m), m, n).';
%!     if strcmp(name, 'bicubic_slopes')
%!       got = ricemath.interp.bicubic_slopes(x, y, z);
%!       assert(size(got), [3 * n * m, 1]);
%!     elseif strcmp(name, 'bicubic')
%!       got = ricemath.interp.bicubic(x, y, z, a(tail + n * m + 1:end), a(1), a(2), rule);
%!     else
%!       got = ricemath.interp.bilinear(x, y, z, a(1), a(2), rule);
%!     end
%!     if isstruct(got), got = [got.value, got.dz_dx, got.dz_dy]; end
%!   elseif strcmp(name, 'find_interval')
%!     got = ricemath.interp.find_interval(a(2:end), a(1));
%!   else
%!     offset = 0;
%!     if strcmp(name, 'cubic_spline_slopes'), offset = 2; end
%!     n = double(a(offset + 1)); x = a(offset + 2:offset + 1 + n);
%!     y = a(offset + 2 + n:offset + 1 + 2 * n);
%!     if strcmp(name, 'cubic_spline_slopes')
%!       got = ricemath.interp.cubic_spline_slopes(x, y, rule, a(1), a(2));
%!     elseif strcmp(name, 'linear_values_sorted')
%!       got = ricemath.interp.linear_values_sorted(x, y, a(2 + 2 * n:end), rule);
%!     elseif strcmp(name, 'cubic_values_sorted')
%!       got = ricemath.interp.cubic_values_sorted(x, y, a(2 + 2 * n:1 + 3 * n), ...
%!                                                    a(2 + 3 * n:end), rule);
%!     else
%!       got = feval(['ricemath.interp.' name], x, y);
%!     end
%!     assert(size(got), [numel(want), 1]);
%!   end
%!   exact(got, want, precision); seen(row, j) = true;
%! end
%! assert(all(seen(:)));
%!test
%! assert(ricemath.interp.check_grid([], 0));
%! assert(ricemath.interp.check_values([]));
%! assert(ricemath.interp.check_grid(single([0; 1]), 2));
%! assert(ricemath.interp.check_values(single([1; 2])));
%! assert(size(ricemath.interp.linear_values_sorted([0 1], [2 3], [])), [0 1]);
%! assert(size(ricemath.interp.cubic_values_sorted([0 1], [2 3], [1 1], [])), [0 1]);
%!test
%! for name = {'akima_slopes', 'makima_slopes', 'pchip_slopes', 'periodic_spline_slopes'}
%!   try
%!     feval(['ricemath.interp.' name{1}], [0 1 2], [0 1]);
%!     error('test:missing_error', 'bad length accepted');
%!   catch err
%!     assert(err.identifier, 'ricemath:interp:length_mismatch');
%!   end
%! end
%!error id=ricemath:interp:length_mismatch ricemath.interp.cubic_spline_slopes([0 1], 0, 1, 0, 0)
%!error id=ricemath:interp:length_mismatch ricemath.interp.bicubic_slopes([0 1], [0 1], [0 1])
%!error id=ricemath:interp:length_mismatch ricemath.interp.bilinear([0 1], [0 1], [0 1], 0, 0)
%!error id=ricemath:interp:length_mismatch ricemath.interp.bicubic([0 1], [0 1], zeros(2), 0, 0, 0)
%!error id=ricemath:interp:too_few_points ricemath.interp.check_grid([], 2)
%!error id=ricemath:interp:too_few_points ricemath.interp.find_interval([], 0)
%!error id=ricemath:interp:invalid_input ricemath.interp.check_values(zeros(2))
%!error id=ricemath:interp:invalid_input ricemath.interp.pchip_slopes(zeros(2), zeros(2))
%!error id=ricemath:interp:invalid_input
%! ricemath.interp.cubic_spline_slopes([0 1], [0 1], 1.5, 0, 0)
