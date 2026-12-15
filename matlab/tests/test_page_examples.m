function test_page_examples()
    % TEST_PAGE_EXAMPLES  Run each page example of docs/matlab.md and compare its output.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    document = fileread(fullfile(root, 'docs', 'matlab.md'));
    pattern = '<!-- page-example -->\n```matlab\n([^`]+)```\n\n```text\n([^`]+)```';
    blocks = regexp(document, pattern, 'tokens');
    % Given the page, when it is read, then each function has an example block.
    assert(numel(blocks) >= 27, 'too few example blocks');
    for k = 1:numel(blocks)
        actual = evalc(blocks{k}{1});
        assert(strcmp(actual, blocks{k}{2}), 'test_page_examples:output', ...
               'page example %d differs: %s', k, strtrim(actual));
    end
end

%!test
%! test_page_examples();
