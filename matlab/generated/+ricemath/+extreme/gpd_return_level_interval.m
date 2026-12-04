function [r, err] = gpd_return_level_interval(period, rate, threshold, scale, shape, cov, z)
%GPD_RETURN_LEVEL_INTERVAL The gpd return level interval result.
%   r = ricemath.extreme.gpd_return_level_interval(period, rate, threshold, scale, shape, cov, z)
%   [r, err] = ricemath.extreme.gpd_return_level_interval(period, rate, threshold, scale, shape, cov, z)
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
%     z  (unitless)
%   Output: r, a column vector.
%   Errors: one output throws ricemath:extreme:<kind name> with the error detail text.
%   Two outputs never throw for a C status: r is [] and err holds the detail.
%
%   Copyright (c) 2026 Kevin J. Rice
    [r, err] = ricemath_extreme_call(nargout, 'gpd_return_level_interval', period, rate, threshold, scale, shape, cov, z);
end
