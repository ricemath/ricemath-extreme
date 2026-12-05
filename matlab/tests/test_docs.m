function test_docs(document)
    % TEST_DOCS Check that the guide contains the executable example and every wrapper.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(which('run_tests'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    script = fullfile(root, 'matlab', 'examples', 'example.m');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    example = regexp(document, '```matlab\n([^`]+)```', 'tokens');
    assert(any(cellfun(@(x) strcmp(x{1}, fileread(script)), example)), ...
           'docs/matlab.md: MATLAB block differs from example.m');
    start = strfind(document, marker);
    assert(numel(start) == 1, 'docs/matlab.md: missing or repeated output marker');
    expected = regexp(document(start:end), '```text\n([^`]+)```', 'tokens', 'once');
    assert(~isempty(expected), 'docs/matlab.md: missing expected output block');
    actual = evalc(fileread(script));
    want = strsplit(expected{1}, '\n');
    got = strsplit(actual, '\n');
    for k = 1:max(numel(want), numel(got))
        assert(k <= numel(want) && k <= numel(got) && strcmp(want{k}, got{k}), ...
               'docs/matlab.md: example output line %d differs', k);
    end
    names = ricemath_extreme_mex('functions');
    for k = 1:numel(names)
        assert(~isempty(strfind(document, ['ricemath.extreme.' names{k} '('])), ...
               'docs/matlab.md: missing function %s', names{k});
    end
    assert(~isempty(strfind(document, 'ricemath.extreme.version()')));
end

%!test
%! % Given the guide, when the example runs, then its code, output and API coverage match.
%! test_docs();

%!test
%! % Given a changed output line, when checked, then the diagnostic names that line.
%! root = fileparts(fileparts(fileparts(which('run_tests'))));
%! document = fileread(fullfile(root, 'docs', 'matlab.md'));
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! start = strfind(document, marker);
%! first = strfind(document(start:end), '```text');
%! pos = start + first + length('```text');
%! document = [document(1:pos), 'changed ', document(pos + 1:end)];
%! caught = false;
%! try
%!   test_docs(document);
%! catch err
%!   caught = true;
%!   assert(~isempty(strfind(err.message, 'output line 1 differs')));
%! end
%! assert(caught);
