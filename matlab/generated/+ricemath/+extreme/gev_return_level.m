function r = gev_return_level(period, loc, scale, shape)
%GEV_RETURN_LEVEL The GEV return level in data units.
%   r = ricemath.extreme.gev_return_level(period, loc, scale, shape)
%
%   Inputs: real arrays, broadcast; the shape of the input is kept.
%   A single input calls the single precision export and gives single.
%     period  (unitless)
%     loc  (data units)
%     scale  (data units)
%     shape  (unitless)
%   Output: r, an array of the broadcast shape.
%   Errors: ricemath:extreme:<kind name>, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    r = ricemath_extreme_call('gev_return_level', period, loc, scale, shape);
end
