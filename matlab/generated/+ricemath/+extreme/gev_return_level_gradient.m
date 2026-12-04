function r = gev_return_level_gradient(period, loc, scale, shape)
%GEV_RETURN_LEVEL_GRADIENT The GEV return level gradient in unitless, unitless and data units, respectively.
%   r = ricemath.extreme.gev_return_level_gradient(period, loc, scale, shape)
%
%   Inputs: real arrays, broadcast; the shape of the input is kept.
%   A single input calls the single precision export and gives single.
%     period  (unitless)
%     loc  (data units)
%     scale  (data units)
%     shape  (unitless)
%   Output: struct r with the fields loc, scale, shape.
%   Errors: ricemath:extreme:<kind name>, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    r = ricemath_extreme_call('gev_return_level_gradient', period, loc, scale, shape);
end
