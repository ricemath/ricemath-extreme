function [r, err] = gpd_return_level_gradient(period, rate, threshold, scale, shape)
%GPD_RETURN_LEVEL_GRADIENT The GPD return level gradient in data units, unitless and data units, respectively.
%   r = ricemath.extreme.gpd_return_level_gradient(period, rate, threshold, scale, shape)
%   [r, err] = ricemath.extreme.gpd_return_level_gradient(period, rate, threshold, scale, shape)
%
%   Inputs: real arrays, broadcast; the shape of the input is kept.
%   A single input calls the single precision export and gives single.
%     period  (unitless)
%     rate  (unitless)
%     threshold  (data units)
%     scale  (data units)
%     shape  (unitless)
%   Output: struct r with the fields rate, scale, shape.
%   Errors: one output throws ricemath:extreme:<kind name> with the error detail text.
%   Two outputs never throw for a C status: r is [] and err holds the detail.
%
%   Copyright (c) 2026 Kevin J. Rice
    [r, err] = ricemath_extreme_call(nargout, 'gpd_return_level_gradient', period, rate, threshold, scale, shape);
end
