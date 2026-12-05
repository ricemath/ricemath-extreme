function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Create an Octave binary package outside the checkout.
    %   archive = build_pkg(out_dir, mex_file)
    %   The MEX binary must match the destination Octave platform and architecture.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    out_dir = external_output(out_dir, root);
    assert(exist(mex_file, 'file') == 3 || exist(mex_file, 'file') == 2, ...
           'build_pkg: MEX file does not exist');
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, '^Version: ([^\n]+)', 'tokens', 'once', 'lineanchors');
    cargo = fileread(fullfile(root, 'Cargo.toml'));
    core = regexp(cargo, '^version = "([^"]+)"', 'tokens', 'once', 'lineanchors');
    assert(strcmp(version{1}, core{1}), 'build_pkg: DESCRIPTION version differs from Cargo');
    if ~exist(out_dir, 'dir')
        mkdir(out_dir);
    end
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    name = ['ricemath-extreme-' version{1}];
    package = fullfile(stage, name);
    mkdir(package);
    copyfile(fullfile(root, 'matlab', 'src'), fullfile(package, 'inst'));
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), ...
             fullfile(package, 'inst', '+ricemath'));
    copyfile(mex_file, fullfile(package, 'inst', ['ricemath_extreme_mex.' mexext()]));
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    [status, listed] = system(['python3 -I ' shell_quote(generator) ' --list']);
    assert(status == 0, 'build_pkg: cannot list public functions');
    names = strsplit(strtrim(listed), '\n');
    fid = fopen(fullfile(package, 'INDEX'), 'w');
    assert(fid >= 0, 'build_pkg: cannot write INDEX');
    close_index = onCleanup(@() fclose(fid));
    fprintf(fid, 'ricemath-extreme >> Extreme value statistics\nPublic API\n');
    for k = 1:numel(names)
        fprintf(fid, '  ricemath.extreme.%s\n', names{k});
    end
    fprintf(fid, '  ricemath.extreme.version\n');
    clear close_index;
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, stage);
end

function output = external_output(output, root)
    % Resolve existing ancestors so symlinks cannot direct staging into the checkout.
    output = make_absolute_filename(output);
    ancestor = output;
    suffix = '';
    while ~exist(ancestor, 'dir')
        [ancestor, leaf, extension] = fileparts(ancestor);
        suffix = fullfile([leaf extension], suffix);
    end
    output = fullfile(canonicalize_file_name(ancestor), suffix);
    root = canonicalize_file_name(root);
    assert(~strcmp(output, root) && ~strncmp(output, [root filesep()], length(root) + 1), ...
           'build_pkg: output must be outside the checkout');
end

function quoted = shell_quote(text)
    % Quote a POSIX shell argument, including any embedded apostrophes.
    quoted = [char(39) strrep(text, char(39), [char(39) char(34) char(39) char(34) char(39)]) ...
              char(39)];
end
