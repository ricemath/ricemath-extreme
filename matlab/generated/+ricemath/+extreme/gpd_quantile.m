function [r, err] = gpd_quantile(p, loc, scale, shape)
%GPD_QUANTILE The GPD quantile in data units.
%   r = ricemath.extreme.gpd_quantile(p, loc, scale, shape)
%   [r, err] = ricemath.extreme.gpd_quantile(p, loc, scale, shape)
%
%   Inputs: real arrays, broadcast; the shape of the input is kept.
%   A single input calls the single precision export and gives single.
%     p  (unitless)
%     loc  (data units)
%     scale  (data units)
%     shape  (unitless)
%   Output: r, an array of the broadcast shape.
%   Errors: one output throws ricemath:extreme:<kind name> with the error detail text.
%   Two outputs never throw for a C status: r is [] and err holds the detail.
%
%   Copyright (c) 2026 Kevin J. Rice
    [r, err] = ricemath_extreme_call(nargout, 'gpd_quantile', p, loc, scale, shape);
end
