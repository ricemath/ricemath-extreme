function r = gpd_observed_information(data, threshold, scale, shape)
%GPD_OBSERVED_INFORMATION The GPD observed information, 4 values row by row in scale, shape order.
%   r = ricemath.extreme.gpd_observed_information(data, threshold, scale, shape)
%
%   Inputs: real vectors for data/cov; all other arguments are scalars.
%   cov has 9 elements row by row; data may be a row or column vector.
%   A single input calls the single precision export and gives single.
%     data  (see the C header)
%     threshold  (data units)
%     scale  (data units)
%     shape  (unitless)
%   Output: r, a column vector.
%   Errors: ricemath:extreme:<kind name>, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    r = ricemath_extreme_call('gpd_observed_information', data, threshold, scale, shape);
end
