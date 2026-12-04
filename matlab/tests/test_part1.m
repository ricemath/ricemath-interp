function test_part1()
    % TEST_PART1 Tests of the part 1 gateway; run them with test('test_part1').
    %   Expected bits come from the Rust run in RICEMATH_INTERP_RESULTS (fixture_results
    %   example), never from values typed by hand.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    disp('run test(''test_part1'')');
end

%!function row = first_row(name)
%!  lines = strsplit(fileread(getenv('RICEMATH_INTERP_RESULTS')), "\n");
%!  for k = 1:numel(lines)
%!    f = strsplit(lines{k}, "\t");
%!    if numel(f) >= 9 && strcmp(f{1}, 'C') && strcmp(f{2}, 'f64') && ...
%!       strcmp(f{5}, name) && strcmp(f{8}, '0')
%!      row = f;
%!      return
%!    end
%!  end
%!  error('no row for %s', name);
%!endfunction
%!function v = bits(text)
%!  parts = strsplit(text, ',');
%!  v = zeros(1, numel(parts));
%!  for k = 1:numel(parts)
%!    h = parts{k};
%!    v(k) = typecast(bitor(bitshift(uint64(hex2dec(h(1:8))), 32), uint64(hex2dec(h(9:16)))), ...
%!                    'double');
%!  end
%!endfunction
%!function ok = same_bits(a, b)
%!  ok = isequal(typecast(a(:).', 'uint64'), typecast(b(:).', 'uint64'));
%!endfunction
%!test
%! f = first_row('linear_eval');
%! a = bits(f{7}); n = a(2); x = a(3:2 + n); y = a(3 + n:2 + 2 * n);
%! r = ricemath.interp.linear_eval(x, y, a(1), str2double(f{6}));
%! assert(same_bits([r.value, r.derivative], bits(f{9})));
%!test
%! f = first_row('cubic_eval');
%! a = bits(f{7}); n = a(2); x = a(3:2 + n); y = a(3 + n:2 + 2 * n);
%! d = a(3 + 2 * n:2 + 3 * n);
%! r = ricemath.interp.cubic_eval(x, y, d, a(1), str2double(f{6}));
%! assert(same_bits([r.value, r.first_derivative, r.second_derivative], bits(f{9})));
%!test
%! f = first_row('bilinear');
%! a = bits(f{7}); n = a(3); m = a(4); x = a(5:4 + n); y = a(5 + n:4 + n + m);
%! z = reshape(a(5 + n + m:4 + n + m + n * m), m, n).';
%! r = ricemath.interp.bilinear(x, y, z, a(1), a(2), str2double(f{6}));
%! assert(same_bits([r.value, r.dz_dx, r.dz_dy], bits(f{9})));
%!test
%! x = [0 1 2]; y = [0 1 4]; t = [0.25 0.5 1.5; 1 0.75 0.1];
%! r = ricemath.interp.linear_eval(x, y, t);
%! assert(size(r.value), size(t));
%! assert(size(r.derivative), size(t));
%! s = ricemath.interp.linear_eval(x, y, t(5));
%! assert(same_bits(s.value, r.value(5)));
%!test
%! r = ricemath.interp.linear_eval(single([0 1 2]), single([0 1 4]), single(0.5));
%! assert(class(r.value), 'single');
%!error id=ricemath:interp:not_increasing ricemath.interp.linear_eval([0 2 1], [0 1 2], 0.5)
%!error id=ricemath:interp:invalid_input ricemath.interp.linear_eval('abc', [0 1 2], 0.5)
%!test
%! tok = regexp(fileread('Cargo.toml'), 'version\s*=\s*"([^"]+)"', 'tokens', 'once');
%! assert(ricemath.interp.version(), tok{1});
%!test
%! [status, text] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(text), "\n");
%! assert(numel(names) >= 9);
%! gateway = ricemath_interp_mex('functions');
%! for k = 1:numel(names)
%!   assert(exist(['matlab/generated/+ricemath/+interp/' names{k} '.m'], 'file'), 2);
%!   assert(strcmp(names{k}, 'version') || any(strcmp(names{k}, gateway)));
%! end
