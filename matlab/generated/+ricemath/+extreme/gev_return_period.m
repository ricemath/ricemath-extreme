function r = gev_return_period(level, loc, scale, shape)
%GEV_RETURN_PERIOD The gev return period result.
%   r = ricemath.extreme.gev_return_period(level, loc, scale, shape)
%
%   Inputs: real arrays, broadcast; the shape of the input is kept.
%   A single input calls the single precision export and gives single.
%     level  (data units)
%     loc  (data units)
%     scale  (data units)
%     shape  (unitless)
%   Output: r, an array of the broadcast shape.
%   Errors: ricemath:extreme:<kind name>, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    r = ricemath_extreme_call('gev_return_period', level, loc, scale, shape);
end
