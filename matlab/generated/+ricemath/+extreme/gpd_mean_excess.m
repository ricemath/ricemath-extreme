function [r, err] = gpd_mean_excess(level, threshold, scale, shape)
%GPD_MEAN_EXCESS The GPD mean excess in data units.
%   r = ricemath.extreme.gpd_mean_excess(level, threshold, scale, shape)
%   [r, err] = ricemath.extreme.gpd_mean_excess(level, threshold, scale, shape)
%
%   Inputs: real arrays, broadcast; the shape of the input is kept.
%   A single input calls the single precision export and gives single.
%     level  (data units)
%     threshold  (data units)
%     scale  (data units)
%     shape  (unitless)
%   Output: r, an array of the broadcast shape.
%   Errors: one output throws ricemath:extreme:<kind name> with the error detail text.
%   Two outputs never throw for a C status: r is [] and err holds the detail.
%
%   Copyright (c) 2026 Kevin J. Rice
    [r, err] = ricemath_extreme_call(nargout, 'gpd_mean_excess', level, threshold, scale, shape);
end
