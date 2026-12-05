function test_pkg(work)
    % TEST_PKG Build, install and load the package without using checkout wrappers.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        work = tempname();
        mkdir(work);
        cleanup = onCleanup(@() rmdir(work, 's'));
        expression = sprintf('addpath(''%s''); test_pkg(''%s'');', ...
                             strrep(fileparts(mfilename('fullpath')), char(39), [char(39) char(39)]), work);
        command = ['octave --no-gui --no-window-system --norc --quiet --eval ' ...
                   shell_quote(expression)];
        [status, output] = system(command);
        assert(status == 0, 'package subprocess failed: %s', output);
        return
    end
    addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
            fullfile(root, 'target', 'matlab'));
    addpath(fullfile(root, 'matlab', 'pkg'));
    mex_file = which('ricemath_extreme_mex');
    reference = ricemath.extreme.gev_cdf(0, 0, 1, 0);
    archive = build_pkg(fullfile(work, 'archive'), mex_file);
    assert(exist(archive, 'file') == 2);
    pkg('prefix', fullfile(work, 'installed'), fullfile(work, 'arch'));
    pkg('local_list', fullfile(work, 'local-list'));
    pkg('global_list', fullfile(work, 'global-list'));
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
            fileparts(mex_file));
    clear ricemath_extreme_mex ricemath_extreme_call;
    pkg('load', 'ricemath-extreme');
    assert(strncmp(which('ricemath_extreme_mex'), work, length(work)));
    assert(strncmp(which('ricemath.extreme.gev_cdf'), work, length(work)));
    assert(ricemath.extreme.gev_cdf(0, 0, 1, 0), reference);
    assert(isa(ricemath.extreme.gev_cdf(single(0), 0, 1, 0), 'single'));
    pkg('unload', 'ricemath-extreme');
    pkg('uninstall', '-local', 'ricemath-extreme');
    assert(isempty(pkg('list')));
end

function quoted = shell_quote(text)
    % Quote the subprocess expression without expanding shell metacharacters.
    quoted = [char(39) strrep(text, char(39), [char(39) char(34) char(39) char(34) char(39)]) ...
              char(39)];
end

%!test
%! % Given a temporary prefix, when built and installed, then only installed code is used.
%! test_pkg();

%!test
%! % Given the checkout as output, when building, then reject it before staging files.
%! root = fileparts(fileparts(fileparts(which('run_tests'))));
%! saved_path = path();
%! cleanup = onCleanup(@() path(saved_path));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! fail('build_pkg(root, which(''ricemath_extreme_mex''))', 'outside the checkout');
