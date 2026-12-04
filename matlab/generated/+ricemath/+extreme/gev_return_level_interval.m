function r = gev_return_level_interval(period, loc, scale, shape, cov, z)
%GEV_RETURN_LEVEL_INTERVAL The gev return level interval result.
%   r = ricemath.extreme.gev_return_level_interval(period, loc, scale, shape, cov, z)
%
%   Inputs: real vectors for data/cov; all other arguments are scalars.
%   cov has 9 elements row by row; data may be a row or column vector.
%   A single input calls the single precision export and gives single.
%     period  (unitless)
%     loc  (data units)
%     scale  (data units)
%     shape  (unitless)
%     cov  (see the C header)
%     z  (unitless)
%   Output: r, a column vector.
%   Errors: ricemath:extreme:<kind name>, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    r = ricemath_extreme_call('gev_return_level_interval', period, loc, scale, shape, cov, z);
end
