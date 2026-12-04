function r = gpd_mean_excess(level, threshold, scale, shape)
%GPD_MEAN_EXCESS The GPD mean excess in data units.
%   r = ricemath.extreme.gpd_mean_excess(level, threshold, scale, shape)
%
%   Inputs: real arrays, broadcast; the shape of the input is kept.
%   A single input calls the single precision export and gives single.
%     level  (data units)
%     threshold  (data units)
%     scale  (data units)
%     shape  (unitless)
%   Output: r, an array of the broadcast shape.
%   Errors: ricemath:extreme:<kind name>, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    r = ricemath_extreme_call('gpd_mean_excess', level, threshold, scale, shape);
end
