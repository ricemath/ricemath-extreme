function r = gpd_return_level(period, rate, threshold, scale, shape)
%GPD_RETURN_LEVEL The GPD return level in data units.
%   r = ricemath.extreme.gpd_return_level(period, rate, threshold, scale, shape)
%
%   Inputs: real arrays, broadcast; the shape of the input is kept.
%   A single input calls the single precision export and gives single.
%     period  (unitless)
%     rate  (unitless)
%     threshold  (data units)
%     scale  (data units)
%     shape  (unitless)
%   Output: r, an array of the broadcast shape.
%   Errors: ricemath:extreme:<kind name>, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    r = ricemath_extreme_call('gpd_return_level', period, rate, threshold, scale, shape);
end
