function [r, err] = gev_r_largest_log_likelihood(data, r, loc, scale, shape)
%GEV_R_LARGEST_LOG_LIKELIHOOD The GEV r-largest log-likelihood in log inverse data units; data holds blocks of r values.
%   r = ricemath.extreme.gev_r_largest_log_likelihood(data, r, loc, scale, shape)
%   [r, err] = ricemath.extreme.gev_r_largest_log_likelihood(data, r, loc, scale, shape)
%
%   Inputs: real vectors for data/cov; all other arguments are scalars.
%   cov has 9 elements row by row; data may be a row or column vector.
%   A single input calls the single precision export and gives single.
%     data  (see the C header)
%     r  (see the C header)
%     loc  (data units)
%     scale  (data units)
%     shape  (unitless)
%   Output: r, a column vector.
%   Errors: one output throws ricemath:extreme:<kind name> with the error detail text.
%   Two outputs never throw for a C status: r is [] and err holds the detail.
%
%   Copyright (c) 2026 Kevin J. Rice
    [r, err] = ricemath_extreme_call(nargout, 'gev_r_largest_log_likelihood', data, r, loc, scale, shape);
end
