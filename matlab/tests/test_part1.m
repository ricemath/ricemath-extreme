function test_part1()
    % TEST_PART1 Tests of the MEX gateway and the generated wrappers (run by run_tests).
    %   The expected bits come from one Rust run (fixture_results, file RICEMATH_EXTREME_RESULTS);
    %   no value is typed by hand.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    printf('The tests of this file are the %%!test blocks below.\n');
end

%!function v = hex_value(h, cls)
%!  v = typecast(uint8(sscanf(h, '%2x')(end:-1:1)'), 'double');
%!  v = cast(v, cls);
%!endfunction

%!function r = rust_rows(id)
%!  fid = fopen(getenv('RICEMATH_EXTREME_RESULTS'), 'r');
%!  r = {};
%!  line = fgetl(fid);
%!  while ischar(line)
%!    f = strsplit(line, "\t", 'CollapseDelimiters', false);
%!    if numel(f) >= 7 && strcmp(f{1}, 'R') && strcmp(f{3}, num2str(id)) && ...
%!       (isempty(f{7}) || strcmp(f{7}, '0')) && numel(r) < 20
%!      cls = 'double';
%!      if strcmp(f{2}, 'f32')
%!        cls = 'single';
%!      end
%!      r{end + 1} = {cls, cellfun(@(h) hex_value(h, cls), strsplit(f{5}, ',')), ...
%!                    cellfun(@(h) hex_value(h, cls), strsplit(f{6}, ','))};
%!    end
%!    line = fgetl(fid);
%!  endwhile
%!  fclose(fid);
%!endfunction

%!function bits = to_bits(x)
%!  if isa(x, 'single')
%!    bits = typecast(x(:), 'uint32');
%!  else
%!    bits = typecast(x(:), 'uint64');
%!  end
%!endfunction

%!function check_rows(name, id, fields)
%!  rows = rust_rows(id);
%!  assert(numel(rows) > 0);
%!  for k = 1:numel(rows)
%!    in = num2cell(rows{k}{2});
%!    got = ricemath.extreme.(name)(in{:});
%!    if ~isempty(fields)
%!      got = cellfun(@(f) got.(f), fields);
%!    end
%!    assert(class(got), rows{k}{1});
%!    assert(to_bits(got), to_bits(rows{k}{3}(:)));
%!  end
%!endfunction

%!test
%! check_rows('gev_pdf', 15, {});

%!test
%! check_rows('gev_return_level', 8, {});

%!test
%! check_rows('gev_l_moments', 29, {'l1', 'l2', 'l3', 't3'});

%!test
%! r = ricemath.extreme.gev_cdf(zeros(2, 3), 0, 1, 0.1);
%! assert(size(r), [2 3]);
%! r = ricemath.extreme.gev_cdf(0, ones(3, 1), 1, 0.1);
%! assert(size(r), [3 1]);
%! s = ricemath.extreme.gev_l_moments(zeros(2, 2), 1, 0.1);
%! assert(size(s.l1), [2 2]);
%! assert(class(ricemath.extreme.gev_cdf(single(0), 0, 1, 0.1)), 'single');

%!test
%! id = '';
%! try
%!   ricemath.extreme.gev_pdf(0, 0, -1, 0.1);
%! catch err
%!   id = err.identifier;
%! end
%! assert(id, 'ricemath:extreme:invalid_input');

%!test
%! here = fileparts(which('run_tests'));
%! text = fileread(fullfile(here, '..', '..', 'Cargo.toml'));
%! tok = regexp(text, '^version\s*=\s*"([^"]+)"', 'tokens', 'once', 'lineanchors');
%! assert(ricemath.extreme.version(), tok{1});

%!test
%! here = fileparts(which('run_tests'));
%! names = ricemath_extreme_mex('functions');
%! assert(numel(names) > 20);
%! for k = 1:numel(names)
%!   assert(exist(fullfile(here, '..', 'generated', '+ricemath', '+extreme', ...
%!                         [names{k} '.m']), 'file') == 2);
%! end
