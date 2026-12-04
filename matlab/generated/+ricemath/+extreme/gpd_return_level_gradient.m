function r = gpd_return_level_gradient(period, rate, threshold, scale, shape)
%GPD_RETURN_LEVEL_GRADIENT The GPD return level gradient in data units, unitless and data units, respectively.
%   r = ricemath.extreme.gpd_return_level_gradient(period, rate, threshold, scale, shape)
%
%   Inputs: real arrays, broadcast; the shape of the input is kept.
%   A single input calls the single precision export and gives single.
%     period  (unitless)
%     rate  (unitless)
%     threshold  (data units)
%     scale  (data units)
%     shape  (unitless)
%   Output: struct r with the fields rate, scale, shape.
%   Errors: ricemath:extreme:<kind name>, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    r = ricemath_extreme_call('gpd_return_level_gradient', period, rate, threshold, scale, shape);
end
