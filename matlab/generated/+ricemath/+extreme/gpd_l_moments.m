function [r, err] = gpd_l_moments(loc, scale, shape)
%GPD_L_MOMENTS The GPD L-moments in data units and unitless L-skewness.
%   r = ricemath.extreme.gpd_l_moments(loc, scale, shape)
%   [r, err] = ricemath.extreme.gpd_l_moments(loc, scale, shape)
%
%   Inputs: real arrays, broadcast; the shape of the input is kept.
%   A single input calls the single precision export and gives single.
%     loc  (data units)
%     scale  (data units)
%     shape  (unitless)
%   Output: struct r with the fields l1, l2, l3, t3.
%   Errors: one output throws ricemath:extreme:<kind name> with the error detail text.
%   Two outputs never throw for a C status: r is [] and err holds the detail.
%
%   Copyright (c) 2026 Kevin J. Rice
    [r, err] = ricemath_extreme_call(nargout, 'gpd_l_moments', loc, scale, shape);
end
