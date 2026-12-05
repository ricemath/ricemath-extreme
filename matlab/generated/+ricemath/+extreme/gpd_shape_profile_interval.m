function [r, err] = gpd_shape_profile_interval(data, threshold, critical)
%GPD_SHAPE_PROFILE_INTERVAL The GPD shape profile interval, 2 values: lower and upper shape.
%   r = ricemath.extreme.gpd_shape_profile_interval(data, threshold, critical)
%   [r, err] = ricemath.extreme.gpd_shape_profile_interval(data, threshold, critical)
%
%   Inputs: real vectors for data/cov; all other arguments are scalars.
%   cov has 9 elements row by row; data may be a row or column vector.
%   A single input calls the single precision export and gives single.
%     data  (see the C header)
%     threshold  (data units)
%     critical  (unitless)
%   Output: r, a column vector.
%   Errors: one output throws ricemath:extreme:<kind name> with the error detail text.
%   Two outputs never throw for a C status: r is [] and err holds the detail.
%
%   Copyright (c) 2026 Kevin J. Rice
    [r, err] = ricemath_extreme_call(nargout, 'gpd_shape_profile_interval', data, threshold, critical);
end
