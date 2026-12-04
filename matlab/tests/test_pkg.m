function test_pkg()
    % TEST_PKG  Build and install in temporary package state, then restore it.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    saved_path = path();
    restore_path = onCleanup(@() path(saved_path));
    addpath(fullfile(root, 'matlab', 'pkg'));
    folder = tempname();
    mkdir(folder);
    clean_folder = onCleanup(@() rmdir(folder, 's'));
    archive = build_pkg(folder, which('ricemath_sampling_mex'));
    [prefix, archprefix] = pkg('prefix');
    local_list = pkg('local_list');
    restore_pkg = onCleanup(@() restore_state(prefix, archprefix, local_list));
    pkg('prefix', fullfile(folder, 'installed'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
            fileparts(which('ricemath_sampling_mex')));
    clear ricemath_sampling_mex ricemath_sampling_call;
    pkg('load', 'ricemath-sampling');
    assert(strncmp(which('ricemath_sampling_mex'), folder, numel(folder)));
    assert(strncmp(which('ricemath.sampling.uniform_open'), folder, numel(folder)));
    assert(isa(ricemath.sampling.uniform_open(uint64(0)), 'double'));
    assert(ricemath.sampling.version(), '0.1.0');
    pkg('unload', 'ricemath-sampling');
    clear ricemath_sampling_mex ricemath_sampling_call;
    pkg('uninstall', '-local', 'ricemath-sampling');
end

function restore_state(prefix, archprefix, local_list)
    % RESTORE_STATE  Restore caller package paths before removing temporary files.
    %   Copyright (c) 2026 Kevin J. Rice
    pkg('prefix', prefix, archprefix);
    pkg('local_list', local_list);
end

%!test
%! test_pkg();
