function test_pkg()
    % TEST_PKG Build, install and load the package without using checkout wrappers.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(which('run_tests'))));
    saved_path = path();
    [prefix, archprefix] = pkg('prefix');
    local_list = pkg('local_list');
    global_list = pkg('global_list');
    work = tempname();
    mkdir(work);
    cleanup = onCleanup(@() restore_package(work, saved_path, prefix, archprefix, ...
                                           local_list, global_list));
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

function restore_package(work, saved_path, prefix, archprefix, local_list, global_list)
    % Restore package configuration even if installation or an assertion fails.
    clear ricemath_extreme_mex ricemath_extreme_call;
    path(saved_path);
    pkg('prefix', prefix, archprefix);
    pkg('local_list', local_list);
    pkg('global_list', global_list);
    if exist(work, 'dir')
        rmdir(work, 's');
    end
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
