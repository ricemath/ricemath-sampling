function test_docs(document)
    % TEST_DOCS  Check the published script, output lines and complete API list.
    %   TEST_DOCS(DOCUMENT) also accepts altered text for the negative test.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    % Given both public names, when help and the guide are checked, then the alias is deprecated.
    assert(~isempty(strfind(document, '`latin_hypercube_centered`')));
    alias = '`latin_hypercube_centred` is a deprecated forwarding alias';
    assert(~isempty(strfind(document, alias)));
    legacy = help('ricemath.sampling.latin_hypercube_centred');
    assert(~isempty(strfind(legacy, 'Deprecated: use latin_hypercube_centered')));
    script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
    block = regexp(document, '```matlab\n([^`]+)```', 'tokens');
    assert(any(cellfun(@(x) strcmp(x{1}, script), block)), 'example script differs');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    expected = regexp(document, [marker, '\s*```text\n([^`]+)```'], 'tokens', 'once');
    assert(~isempty(expected), 'missing expected output block');
    actual = evalc(script);
    wanted = strsplit(expected{1}, '\n', 'collapsedelimiters', false);
    got = strsplit(actual, '\n', 'collapsedelimiters', false);
    for k = 1:max(numel(wanted), numel(got))
        assert(k <= numel(wanted) && k <= numel(got) && strcmp(wanted{k}, got{k}), ...
               'test_docs:output', 'example output line %d differs', k);
    end
    [status, names] = system(['python3 -I "', root, '/tools/matlab/gen_mex.py" --list']);
    assert(status == 0);
    for name = strsplit(strtrim(names), '\n')
        assert(~isempty(strfind(document, ['`', name{1}, '`'])), ['missing API ', name{1}]);
    end
end

%!test
%! test_docs();

%!test
%! document = fileread('docs/matlab.md');
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! at = strfind(document, marker);
%! tail = document(at:end);
%! tail = regexprep(tail, '(```text\n)[^\n]+', '$1changed output', 'once');
%! try
%!   test_docs([document(1:at - 1), tail]);
%!   error('test:missing', 'changed output was accepted');
%! catch err
%!   assert(err.identifier, 'test_docs:output');
%!   assert(~isempty(strfind(err.message, 'line 1')));
%! end
