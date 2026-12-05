% EXAMPLE Compute typical extreme-value statistics and inspect an error.
%   Copyright (c) 2026 Kevin J. Rice
level = ricemath.extreme.gev_return_level(100, 10, 2, 0.1);
fprintf('gev_return_level: %.12g\n', level);
probability = ricemath.extreme.gev_cdf(level, 10, 2, 0.1);
fprintf('gev_cdf: %.12g\n', probability);
moments = ricemath.extreme.gpd_l_moments(0, 2, 0.1);
fprintf('gpd_l_moments: %.12g %.12g %.12g %.12g\n', ...
        moments.l1, moments.l2, moments.l3, moments.t3);
excess = ricemath.extreme.mean_excess([1, 2, 4, 6], 2);
fprintf('mean_excess: %.12g\n', excess);
mean_value = ricemath.extreme.gpd_mean(single(0), 2, 0.1);
fprintf('gpd_mean (single): %.12g\n', mean_value);
[value, err] = ricemath.extreme.gev_cdf(0, 0, -1, 0);
fprintf('error: %.12g %s %s: %s\n', err.status, err.kind_name, err.field, err.reason);
