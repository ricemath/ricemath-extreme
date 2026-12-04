function r = gev_l_moments(loc, scale, shape)
%GEV_L_MOMENTS The GEV L-moments in data units and unitless L-skewness.
%   r = ricemath.extreme.gev_l_moments(loc, scale, shape)
%
%   Inputs: real arrays, broadcast; the shape of the input is kept.
%   A single input calls the single precision export and gives single.
%     loc  (data units)
%     scale  (data units)
%     shape  (unitless)
%   Output: struct r with the fields l1, l2, l3, t3.
%   Errors: ricemath:extreme:<kind name>, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    r = ricemath_extreme_call('gev_l_moments', loc, scale, shape);
end
