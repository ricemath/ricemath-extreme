function [r, err] = gpd_return_level_variance(period, rate, threshold, scale, shape, cov)
%GPD_RETURN_LEVEL_VARIANCE The GPD return level variance in squared data units.
%   r = ricemath.extreme.gpd_return_level_variance(period, rate, threshold, scale, shape, cov)
%   [r, err] = ricemath.extreme.gpd_return_level_variance(period, rate, threshold, scale, shape, cov)
%
%   Inputs: real vectors for data/cov; all other arguments are scalars.
%   cov has 9 elements row by row; data may be a row or column vector.
%   A single input calls the single precision export and gives single.
%     period  (unitless)
%     rate  (unitless)
%     threshold  (data units)
%     scale  (data units)
%     shape  (unitless)
%     cov  (see the C header)
%   Output: r, a column vector.
%   Errors: one output throws ricemath:extreme:<kind name> with the error detail text.
%   Two outputs never throw for a C status: r is [] and err holds the detail.
%
%   Copyright (c) 2026 Kevin J. Rice
    [r, err] = ricemath_extreme_call(nargout, 'gpd_return_level_variance', period, rate, threshold, scale, shape, cov);
end
