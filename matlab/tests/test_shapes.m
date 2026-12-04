function test_shapes()
    % TEST_SHAPES Slice and buffer wrappers match one native Rust run, at both precisions.
    %   Expected bits and input bits come from fixture_results (RICEMATH_EXTREME_RESULTS).
    %   Copyright (c) 2026 Kevin J. Rice
    printf('The tests of this file are the %%!test blocks below.\n');
end

%!function v = decode_bits(text, cls)
%!  v = cellfun(@(h) typecast(uint8(sscanf(h, '%2x')(end:-1:1)'), 'double'), ...
%!              strsplit(text, ','));
%!  v = cast(v, cls);
%!endfunction

%!function bits = raw_bits(x)
%!  if isa(x, 'single')
%!    bits = typecast(x(:), 'uint32');
%!  else
%!    bits = typecast(x(:), 'uint64');
%!  end
%!endfunction

%!function assert_bad(name, args)
%!  id = '';
%!  try
%!    ricemath.extreme.(name)(args{:});
%!  catch err
%!    id = err.identifier;
%!  end
%!  assert(id, 'ricemath:extreme:invalid_input');
%!endfunction

%!test
%! names = {'sample_l_moments', 'gev_fit_pwm', 'gpd_fit_pwm', 'gev_fit_mle', ...
%!          'gpd_fit_mle', 'gev_log_likelihood', 'gpd_log_likelihood', 'mean_excess', ...
%!          'gev_return_level_variance', 'gpd_return_level_variance', ...
%!          'gpd_profile_log_likelihood', 'gpd_shape_profile_interval', ...
%!          'gev_r_largest_log_likelihood', 'point_process_log_likelihood', ...
%!          'gev_score', 'gev_observed_information', 'gpd_score', ...
%!          'gpd_observed_information', 'gev_return_level_interval', ...
%!          'gpd_return_level_interval', 'runs_cluster_count', 'runs_extremal_index', ...
%!          'intervals_extremal_index', 'hill_estimator', 'moment_estimator', ...
%!          'pickands_estimator'};
%! ids = [0:7, 12, 14, 31:38, 43:50];
%! counts = [0, 0, 1, 0, 1, 3, 3, 1, 4, 5, 2, 2, 4, 5, 3, 3, 3, 3, 4, 5, 2, 2, 1, 1, 1, 1];
%! seen = zeros(26, 2);
%! fid = fopen(getenv('RICEMATH_EXTREME_RESULTS'), 'r');
%! assert(fid >= 0);
%! unwind_protect
%!   columns = textscan(fid, '%s%s%d%s%s%s%d%s', 'Delimiter', "\t");
%!   for j = 1:26
%!     for precision = 1:2
%!       cls = 'double';
%!       tag = 'f64';
%!       if precision == 2
%!         cls = 'single';
%!         tag = 'f32';
%!       end
%!       row = find(columns{3} == ids(j) & columns{7} == 0 & ...
%!                  strcmp(columns{2}, tag), 1);
%!       assert(~isempty(row));
%!       f = {[], [], [], [], columns{5}{row}, columns{6}{row}};
%!       a = decode_bits(f{5}, cls);
%!       n = counts(j);
%!       args = num2cell(a(1:n));
%!       if any(j == [9, 10, 19, 20])
%!         args{end + 1} = a(n + (1:9));
%!         if any(j == [19, 20])
%!           args{end + 1} = a(end);
%!         end
%!         bad = args;
%!         bad{n + 1} = a(1:8);
%!       else
%!         args = [{a(n + 1:end)}, args];
%!         bad = args;
%!         bad{1} = zeros(2, 2, cls);
%!       end
%!       vector_arg = 1;
%!       if any(j == [9, 10, 19, 20])
%!         vector_arg = n + 1;
%!       end
%!       for orientation = 1:2
%!         args{vector_arg} = args{vector_arg}(:);
%!         if orientation == 2
%!           args{vector_arg} = args{vector_arg}';
%!         end
%!         got = ricemath.extreme.(names{j})(args{:});
%!         if isstruct(got)
%!           got = cell2mat(struct2cell(got));
%!         else
%!           assert(size(got, 2), 1);
%!         end
%!         assert(class(got), cls);
%!         assert(raw_bits(got), raw_bits(decode_bits(f{6}, cls)));
%!         assert_bad(names{j}, bad);
%!       end
%!       seen(j, precision) = 1;
%!     end
%!   end
%! unwind_protect_cleanup
%!   fclose(fid);
%! end_unwind_protect
%! assert(seen, ones(26, 2));

%!test
%! assert_bad('runs_cluster_count', {[], 0, 1});
%! r = ricemath.extreme.point_process_log_likelihood([], 0, 1, 0, 1, 0);
%! assert(isfinite(r));
%! assert_bad('gev_log_likelihood', {[], 0, 1, 0});
%! for k = {-1, 0.5, Inf, NaN, 2^64}
%!   assert_bad('runs_cluster_count', {[1, 2], 0, k{1}});
%! end
%! assert_bad('gev_score', {[1, 2], [0, 1], 1, 0});
%! assert_bad('gev_score', {sparse([1, 2]), 0, 1, 0});
