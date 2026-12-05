function [r, err] = gpd_log_likelihood(data, threshold, scale, shape)
%GPD_LOG_LIKELIHOOD The GPD sample log-likelihood in log inverse data units.
%   r = ricemath.extreme.gpd_log_likelihood(data, threshold, scale, shape)
%   [r, err] = ricemath.extreme.gpd_log_likelihood(data, threshold, scale, shape)
%
%   Inputs: real vectors for data/cov; all other arguments are scalars.
%   cov has 9 elements row by row; data may be a row or column vector.
%   A single input calls the single precision export and gives single.
%     data  (see the C header)
%     threshold  (data units)
%     scale  (data units)
%     shape  (unitless)
%   Output: r, a column vector.
%   Errors: one output throws ricemath:extreme:<kind name> with the error detail text.
%   Two outputs never throw for a C status: r is [] and err holds the detail.
%
%   Copyright (c) 2026 Kevin J. Rice
    [r, err] = ricemath_extreme_call(nargout, 'gpd_log_likelihood', data, threshold, scale, shape);
end
