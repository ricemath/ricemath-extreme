function r = gpd_profile_log_likelihood(data, threshold, shape)
%GPD_PROFILE_LOG_LIKELIHOOD The GPD profile at a fixed shape, 2 values: the maximizing scale and the profile log-likelihood.
%   r = ricemath.extreme.gpd_profile_log_likelihood(data, threshold, shape)
%
%   Inputs: real vectors for data/cov; all other arguments are scalars.
%   cov has 9 elements row by row; data may be a row or column vector.
%   A single input calls the single precision export and gives single.
%     data  (see the C header)
%     threshold  (data units)
%     shape  (unitless)
%   Output: r, a column vector.
%   Errors: ricemath:extreme:<kind name>, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    r = ricemath_extreme_call('gpd_profile_log_likelihood', data, threshold, shape);
end
