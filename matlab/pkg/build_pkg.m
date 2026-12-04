function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG  Stage an Octave package outside the checkout and return its tarball.
    %   ARCHIVE = build_pkg(OUT_DIR, MEX_FILE) uses a compiled host MEX file.
    %   OUT_DIR must be outside the repository; existing contents are preserved.
    %   Errors: invalid output directory, missing inputs or a failed file operation.
    %   Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    root = fileparts(fileparts(here));
    destination = resolve_directory(out_dir);
    assert(~strcmp(destination, root) && ...
           ~strncmp(destination, [root, filesep()], numel(root) + 1), ...
           'build_pkg:directory', 'output directory must be outside the checkout');
    assert(exist(mex_file, 'file') ~= 0, 'MEX file does not exist');
    description = fileread(fullfile(here, 'DESCRIPTION'));
    version = regexp(description, '(?m)^Version: ([^\n]+)', 'tokens', 'once');
    cargo = fileread(fullfile(root, 'Cargo.toml'));
    crate_version = regexp(cargo, '(?m)^version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(version{1}, crate_version{1}), 'package version differs from Cargo.toml');
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    quoted = ['''', strrep(generator, '''', '''"''"'''), ''''];
    [status, names] = system(['python3 -I ', quoted, ' --list']);
    assert(status == 0, 'cannot list public functions');
    if ~isfolder(destination)
        [ok, message] = mkdir(destination);
        assert(ok, message);
    end
    stage = tempname(destination);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    name = ['ricemath-sampling-', version{1}];
    package = fullfile(stage, name);
    inst = fullfile(package, 'inst');
    mkdir(inst);
    checked_copy(fullfile(root, 'matlab', 'src', '*'), inst);
    checked_copy(fullfile(root, 'matlab', 'generated', '+ricemath'), inst);
    checked_copy(mex_file, fullfile(inst, ['ricemath_sampling_mex.', mexext()]));
    checked_copy(fullfile(here, 'DESCRIPTION'), package);
    checked_copy(fullfile(root, 'LICENSE-MIT'), package);
    checked_copy(fullfile(root, 'LICENSE-APACHE'), package);
    checked_copy(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    fid = fopen(fullfile(package, 'INDEX'), 'w');
    assert(fid >= 0, 'cannot write package INDEX');
    close_index = onCleanup(@() fclose(fid));
    fprintf(fid, 'ricemath-sampling >> RiceMath sampling\nSampling\n');
    for entry = strsplit(strtrim(names), '\n')
        fprintf(fid, ' ricemath.sampling.%s\n', entry{1});
    end
    clear close_index;
    archive = fullfile(destination, [name, '.tar.gz']);
    tar(archive, {name}, stage);
end

function resolved = resolve_directory(folder)
    % RESOLVE_DIRECTORY  Resolve symlinks before checking a not-yet-created destination.
    %   Copyright (c) 2026 Kevin J. Rice
    assert(ischar(folder) && ~isempty(folder), 'output directory must be a nonempty path');
    resolved = canonicalize_file_name(folder);
    if isempty(resolved)
        [parent, leaf, extension] = fileparts(make_absolute_filename(folder));
        assert(~isempty(leaf), 'invalid output directory');
        resolved = fullfile(resolve_directory(parent), [leaf, extension]);
    end
end

function checked_copy(source, destination)
    % CHECKED_COPY  Report a failed staging copy immediately.
    %   Copyright (c) 2026 Kevin J. Rice
    [ok, message] = copyfile(source, destination);
    assert(ok, message);
end
