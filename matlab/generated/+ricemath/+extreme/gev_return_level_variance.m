function r = gev_return_level_variance(period, loc, scale, shape, cov)
%GEV_RETURN_LEVEL_VARIANCE The GEV return level variance in squared data units.
%   r = ricemath.extreme.gev_return_level_variance(period, loc, scale, shape, cov)
%
%   Inputs: real vectors for data/cov; all other arguments are scalars.
%   cov has 9 elements row by row; data may be a row or column vector.
%   A single input calls the single precision export and gives single.
%     period  (unitless)
%     loc  (data units)
%     scale  (data units)
%     shape  (unitless)
%     cov  (see the C header)
%   Output: r, a column vector.
%   Errors: ricemath:extreme:<kind name>, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    r = ricemath_extreme_call('gev_return_level_variance', period, loc, scale, shape, cov);
end
