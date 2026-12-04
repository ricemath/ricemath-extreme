function r = gpd_l_kurtosis(shape)
%GPD_L_KURTOSIS The gpd l kurtosis result.
%   r = ricemath.extreme.gpd_l_kurtosis(shape)
%
%   Inputs: real arrays, broadcast; the shape of the input is kept.
%   A single input calls the single precision export and gives single.
%     shape  (unitless)
%   Output: r, an array of the broadcast shape.
%   Errors: ricemath:extreme:<kind name>, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    r = ricemath_extreme_call('gpd_l_kurtosis', shape);
end
