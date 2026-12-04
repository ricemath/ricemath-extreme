function r = gpd_return_level_interval(period, rate, threshold, scale, shape, cov, z)
%GPD_RETURN_LEVEL_INTERVAL The gpd return level interval result.
%   r = ricemath.extreme.gpd_return_level_interval(period, rate, threshold, scale, shape, cov, z)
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
%   Errors: ricemath:extreme:<kind name>, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    r = ricemath_extreme_call('gpd_return_level_interval', period, rate, threshold, scale, shape, cov, z);
end
