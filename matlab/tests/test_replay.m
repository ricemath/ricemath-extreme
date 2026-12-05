function test_replay()
    % TEST_REPLAY Replay every fixture result line through the public wrappers.
    %   The file named by RICEMATH_EXTREME_RESULTS holds R lines (type, function number, label,
    %   argument bits, result bits, status, field) and one END line with the row count.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_EXTREME_RESULTS');
    if isempty(path)
        error('test_replay:unset', ...
              'RICEMATH_EXTREME_RESULTS is not set: name the fixture results file');
    end
    tic;
    names = function_order();
    layouts = cellfun(@wrapper_layout, names, 'UniformOutput', false);
    funs = cellfun(@(n) str2func(['ricemath.extreme.' n]), names, 'UniformOutput', false);
    seen = false(2, numel(names));
    lines = strsplit(strtrim(fileread(path)), "\n");
    count = 0;
    endcount = -1;
    diffs = {};
    for k = 1:numel(lines)
        if strncmp(lines{k}, 'END ', 4)
            endcount = str2double(lines{k}(5:end));
            continue
        end
        f = strsplit(lines{k}, "\t", 'CollapseDelimiters', false);
        assert(numel(f) == 8 && strcmp(f{1}, 'R'), 'line %d is not an R line', k);
        count = count + 1;
        idx = str2double(f{3}) + 1;
        single_type = strcmp(f{2}, 'f32');
        seen(1 + single_type, idx) = true;
        got = replay_row(funs{idx}, names{idx}, layouts{idx}, single_type, f{5});
        want = {f{6}, str2double(f{7}), f{8}};
        if ~isequal(got, want)
            diffs{end + 1} = sprintf('line %d, %s %s: want %s/%d/%s, got %s/%d/%s', k, ...
                                     names{idx}, f{2}, want{:}, got{:});
        end
    end
    if endcount ~= count
        diffs{end + 1} = sprintf('END count %d differs from %d rows', endcount, count);
    end
    for t = 1:2
        for i = find(~seen(t, :))
            diffs{end + 1} = sprintf('no fixture line for %s', names{i});
        end
    end
    printf('replayed %d lines in %.1f s; %d differences\n', count, toc, numel(diffs));
    printf('%s\n', diffs{1:min(10, numel(diffs))});
    assert(isempty(diffs), '%d replay differences', numel(diffs));
end

function names = function_order()
    % The function numbers of the R lines: the order of FUNCTION_NAMES in the WebAssembly crate.
    here = fileparts(mfilename('fullpath'));
    text = fileread(fullfile(here, '..', '..', 'wasm', 'src', 'lib.rs'));
    block = regexp(text, 'FUNCTION_NAMES: \[[^=]*= *\[(.*?)\];', 'tokens', 'once');
    names = regexp(block{1}, 'c"(\w+)"', 'tokens');
    names = cellfun(@(c) c{1}, names, 'UniformOutput', false);
    assert(numel(names) == 51, 'expected 51 function names, found %d', numel(names));
end

function names = wrapper_layout(name)
    % The argument names of the public wrapper, read from its first line.
    here = fileparts(mfilename('fullpath'));
    text = fileread(fullfile(here, '..', 'generated', '+ricemath', '+extreme', [name '.m']));
    list = regexp(text, '=\s*\w+\(([^)]*)\)', 'tokens', 'once');
    names = strtrim(strsplit(list{1}, ','));
end

function got = replay_row(fun, name, layout, single_type, argbits)
    % Call the wrapper with the argument bits; return {result bits, status, field}.
    flat = hex_to_double(argbits);
    if single_type
        flat = single(flat);
    end
    args = cell(1, numel(layout));
    pos = 1;
    for j = 1:numel(layout)
        if strcmp(layout{j}, 'data')
            continue
        end
        n = 1 + 8 * strcmp(layout{j}, 'cov');
        args{j} = flat(pos:pos + n - 1);
        pos = pos + n;
    end
    for j = find(strcmp(layout, 'data'))
        args{j} = flat(pos:end);
    end
    try
        [r, err] = fun(args{:});
    catch e
        error('%s: %s (arguments %s)', name, e.message, argbits);
    end
    if isempty(err)
        if isstruct(r)
            r = cellfun(@(c) r.(c)(:)', fieldnames(r), 'UniformOutput', false);
            r = [r{:}];
        end
        got = {double_to_hex(r), 0, '-'};
    else
        field = err.field;
        if isempty(field)
            field = '-';
        end
        got = {'', err.status, field};
    end
end

function v = hex_to_double(text)
    % Decode comma separated big endian hex words into doubles.
    bytes = uint8(sscanf(strrep(text, ',', ''), '%2x'));
    v = typecast(reshape(flipud(reshape(bytes, 8, [])), [], 1), 'double')';
end

function text = double_to_hex(v)
    % Encode doubles as comma separated big endian hex words; no result is empty text.
    if isempty(v)
        text = '';
        return
    end
    bytes = flipud(reshape(typecast(double(v(:)'), 'uint8'), 8, []));
    words = reshape(sprintf('%02x', bytes), 16, [])';
    text = strjoin(cellstr(words)', ',');
end

%!test
%! % Given the results file, every line has the same status, bits and detail field.
%! test_replay();

%!test
%! % Given RICEMATH_EXTREME_RESULTS unset, the test fails with a message naming it.
%! old = getenv('RICEMATH_EXTREME_RESULTS');
%! unsetenv('RICEMATH_EXTREME_RESULTS');
%! caught = '';
%! try
%!   test_replay();
%! catch e
%!   caught = e.message;
%! end
%! setenv('RICEMATH_EXTREME_RESULTS', old);
%! assert(! isempty(strfind(caught, 'RICEMATH_EXTREME_RESULTS')));
