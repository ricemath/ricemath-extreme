function r = gpd_cdf(x, loc, scale, shape)
%GPD_CDF The GPD cdf in unitless probability.
%   r = ricemath.extreme.gpd_cdf(x, loc, scale, shape)
%
%   Inputs: real arrays, broadcast; the shape of the input is kept.
%   A single input calls the single precision export and gives single.
%     x  (data units)
%     loc  (data units)
%     scale  (data units)
%     shape  (unitless)
%   Output: r, an array of the broadcast shape.
%   Errors: ricemath:extreme:<kind name>, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    r = ricemath_extreme_call('gpd_cdf', x, loc, scale, shape);
end
