% TEST_COVERAGE Check the documented exclusions for caller-owned C buffers.
% Copyright (c) 2026 Kevin J. Rice
%!test
%! names = {'aaa_work_len', 'bspline_work_len', 'rbf_coef_len', 'rbf_tail_len', ...
%!          'rbf_work_len', 'smoothing_spline_work_len', 'tricubic_slopes_len'};
%! table = fileread('docs/language-coverage.md');
%! document = fileread('docs/matlab.md');
%! for k = 1:numel(names)
%!   prefix = ['| matlab | `' names{k} '` | '];
%!   rows = strsplit(table, sprintf('\n'));
%!   found = rows(strncmp(rows, prefix, numel(prefix)));
%!   assert(numel(found) == 1, ['expected one MATLAB exclusion for ' names{k}]);
%!   assert(~isempty(strfind(found{1}, 'gateway')), 'exclusion must explain buffer ownership');
%!   assert(~isempty(strfind(document, ['`' names{k} '`'])), 'language page must name the helper');
%! end
