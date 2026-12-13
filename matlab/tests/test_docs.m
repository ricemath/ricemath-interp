function test_docs(document)
    % TEST_DOCS Keep the example, its output, and the API table equal to the document.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    script = fullfile(root, 'matlab', 'examples', 'example.m');
    block = regexp(document, '```matlab\n([\s\S]*?)```', 'tokens');
    assert(any(cellfun(@(b) strcmp(b{1}, fileread(script)), block)), ...
           'document MATLAB block differs from matlab/examples/example.m');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    start = strfind(document, marker);
    assert(numel(start) == 1, 'expected exactly one example output marker');
    block = regexp(document(start:end), '```text\n([\s\S]*?)```', 'tokens', 'once');
    assert(~isempty(block), 'missing example output block');
    actual = evalc('eval(fileread(script))');
    want = strsplit(block{1}, sprintf('\n'), 'CollapseDelimiters', false);
    got = strsplit(actual, sprintf('\n'), 'CollapseDelimiters', false);
    for k = 1:max(numel(want), numel(got))
        assert(k <= numel(want) && k <= numel(got) && strcmp(want{k}, got{k}), ...
               'example output differs at line %d', k);
    end
    check_function_examples(document);
    [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0);
    names = strsplit(strtrim(names), sprintf('\n'));
    for k = 1:numel(names)
        assert(~isempty(strfind(document, ['ricemath.interp.' names{k} '('])), ...
               'document does not name function %s', names{k});
    end
end

function check_function_examples(document)
    % CHECK_FUNCTION_EXAMPLES Run each marked example block and compare its output with the next text block.
    pattern = ['<!-- example -->\n```matlab\n([\s\S]*?)```\n\n', ...
               '```text\n([\s\S]*?)```'];
    pairs = regexp(document, pattern, 'tokens');
    assert(numel(pairs) >= 18, 'expected an example for each function');
    for k = 1:numel(pairs)
        actual = run_block(pairs{k}{1});
        assert(strcmp(actual, pairs{k}{2}), 'function example %d output differs', k);
    end
end

function out = run_block(code)
    % RUN_BLOCK Run example code in its own workspace and return what it prints.
    out = evalc(code);
end

%!test
%! test_docs();
%!test
%! text = fileread('docs/matlab.md');
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! start = strfind(text, marker);
%! tail = text(start:end);
%! tail = regexprep(tail, '(```text\n)[^\n]*', '$1changed output', 'once');
%! text = [text(1:start - 1) tail];
%! fail('test_docs(text)', 'example output differs at line 1');
