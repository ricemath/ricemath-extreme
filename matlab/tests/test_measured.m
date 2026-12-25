function test_measured()
    % TEST_MEASURED Scalar structs with value and std_dev: results, errors, warnings, limits.
    %   Copyright (c) 2026 Kevin J. Rice
    printf('The tests of this file are the %%!test blocks below.\n');
end

%!function [fn, label] = split_row_name(name)
%!  fn = name;
%!  label = 'value';
%!  m = regexp(name, '^(gev|gpd)_(l1|l2|l3)$', 'tokens');
%!  if ~isempty(m)
%!    fn = [m{1}{1} '_l_moments'];
%!    label = m{1}{2};
%!    return
%!  end
%!  m = regexp(name, '^(.*_gradient)_([012])$', 'tokens');
%!  if ~isempty(m)
%!    fn = m{1}{1};
%!    names = {'loc', 'scale', 'shape'};
%!    if strncmp(fn, 'gpd', 3)
%!      names = {'rate', 'scale', 'shape'};
%!    end
%!    label = names{str2double(m{1}{2}) + 1};
%!  end
%!endfunction

%!function args = measured_args(inputs, sds, mask)
%!  args = cell(1, numel(inputs));
%!  for k = 1:numel(inputs)
%!    if mask(k)
%!      args{k} = struct('value', inputs(k), 'std_dev', sds(k));
%!    else
%!      args{k} = inputs(k);
%!    end
%!  end
%!endfunction

%!test
%! % Given the plain numbers, the plain call returns a double and is unchanged by the measured path.
%! r = ricemath.extreme.gev_cdf(12, 10, 2, 0.1);
%! assert(isa(r, 'double'));
%! assert(isnumeric(r) && ~isstruct(r));
%! s = ricemath.extreme.gev_cdf(single(12), 10, 2, 0.1);
%! assert(isa(s, 'single'));
%! m = ricemath.extreme.gev_cdf(12, 10, 2, struct('value', 0.1, 'std_dev', 0.01));
%! assert(m.value, r);
%! assert(m.std_dev > 0);
%! assert(size(m.gradient), [1 4]);

%!test
%! % Given the reference table, std_dev and gradient agree and nominal bits equal the plain result.
%! warning('off', 'ricemath:extreme:near_limit');
%! lines = strsplit(fileread('tests/data/uncertain_reference.tsv'), "\n");
%! checked = 0;
%! for k = 1:numel(lines)
%!   if isempty(lines{k}) || lines{k}(1) == '#'
%!     continue
%!   end
%!   f = strsplit(lines{k}, "\t");
%!   n = (numel(f) - 1) / 2;
%!   [fn, label] = split_row_name(f{1});
%!   v = cellfun(@str2double, f(2:end));
%!   inputs = v(1:n);
%!   grad = v(n + 1:end);
%!   sds = 0.01 * (abs(inputs) + 1);
%!   fh = str2func(['ricemath.extreme.' fn]);
%!   plain = fh(num2cell(inputs){:});
%!   if isstruct(plain)
%!     plain = plain.(label);
%!   end
%!   for mask = {true(1, n), [true false(1, n - 1)], [false(1, n - 1) true]}
%!     a = measured_args(inputs, sds, mask{1});
%!     r = fh(a{:});
%!     if ~strcmp(label, 'value')
%!       r = r.(label);
%!     end
%!     assert(isequal(r.value, plain), [f{1} ': nominal bits']);
%!     assert(max(abs(r.gradient - grad) ./ max(1, abs(grad))) <= 1e-7, [f{1} ': gradient']);
%!     sd = sqrt(sum((grad(mask{1}) .* sds(mask{1})) .^ 2));
%!     assert(abs(r.std_dev - sd) <= 1e-7 * max(1, sd), [f{1} ': std_dev']);
%!   end
%!   a = measured_args(inputs, zeros(1, n), true(1, n));
%!   z = fh(a{:});
%!   if ~strcmp(label, 'value')
%!     z = z.(label);
%!   end
%!   assert(z.std_dev, 0);
%!   checked = checked + 1;
%! end
%! assert(checked > 400);

%!test
%! % Given bad inputs, the call is rejected with the reason.
%! % Given a bad deviation, the error names std_dev.
%! bad = {-1, Inf, NaN};
%! for k = 1:3
%!   caught = false;
%!   try
%!     ricemath.extreme.gev_cdf(struct('value', 12, 'std_dev', bad{k}), 10, 2, 0.1);
%!   catch err
%!     caught = true;
%!     assert(err.identifier, 'ricemath:extreme:invalid_input');
%!     assert(~isempty(strfind(err.message, 'std_dev')));
%!   end
%!   assert(caught);
%! end
%! caught = false;
%! try
%!   ricemath.extreme.gev_cdf(struct('value', {1, 2}, 'std_dev', {0, 0}), 10, 2, 0.1);
%! catch err
%!   caught = true;
%!   assert(~isempty(strfind(err.message, 'struct array')));
%! end
%! assert(caught);
%! caught = false;
%! try
%!   ricemath.extreme.gev_cdf(12, 10, struct('value', -2, 'std_dev', 0.1), 0.1);
%! catch err
%!   caught = true;
%!   assert(err.identifier, 'ricemath:extreme:invalid_input');
%!   assert(err.message, 'invalid input scale: must be finite and greater than 0');
%! end
%! assert(caught);
%! [r, err] = ricemath.extreme.gev_cdf(12, 10, struct('value', -2, 'std_dev', 0.1), 0.1);
%! assert(isempty(r));
%! assert(err.field, 'scale');

%!test
%! % Given an interval that leaves the range, the full result comes with a near_limit warning.
%! lastwarn('');
%! warning('on', 'ricemath:extreme:near_limit');
%! m = ricemath.extreme.gev_mean(10, 2, struct('value', 0.9, 'std_dev', 0.2));
%! [msg, id] = lastwarn();
%! assert(id, 'ricemath:extreme:near_limit');
%! assert(~isempty(strfind(msg, 'shape')));
%! assert(isfinite(m.value) && isfinite(m.std_dev));

%!test
%! % Given several outputs, each output has its own struct, and unavailable is absent when all work.
%! m = ricemath.extreme.gev_l_moments(10, 2, struct('value', 0.1, 'std_dev', 0.01));
%! assert(isfield(m, 'l1') && isfield(m, 'l2') && isfield(m, 'l3'));
%! assert(~isfield(m, 'unavailable'));
%! assert(m.l2.std_dev > 0);
