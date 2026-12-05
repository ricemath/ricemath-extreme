function [r, err] = gev_l_kurtosis(shape)
%GEV_L_KURTOSIS The gev l kurtosis result.
%   r = ricemath.extreme.gev_l_kurtosis(shape)
%   [r, err] = ricemath.extreme.gev_l_kurtosis(shape)
%
%   Inputs: real arrays, broadcast; the shape of the input is kept.
%   A single input calls the single precision export and gives single.
%     shape  (unitless)
%   Output: r, an array of the broadcast shape.
%   Errors: one output throws ricemath:extreme:<kind name> with the error detail text.
%   Two outputs never throw for a C status: r is [] and err holds the detail.
%
%   Copyright (c) 2026 Kevin J. Rice
    [r, err] = ricemath_extreme_call(nargout, 'gev_l_kurtosis', shape);
end
