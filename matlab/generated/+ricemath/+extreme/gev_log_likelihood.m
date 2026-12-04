function r = gev_log_likelihood(data, loc, scale, shape)
%GEV_LOG_LIKELIHOOD The GEV sample log-likelihood in log inverse data units.
%   r = ricemath.extreme.gev_log_likelihood(data, loc, scale, shape)
%
%   Inputs: real vectors for data/cov; all other arguments are scalars.
%   cov has 9 elements row by row; data may be a row or column vector.
%   A single input calls the single precision export and gives single.
%     data  (see the C header)
%     loc  (data units)
%     scale  (data units)
%     shape  (unitless)
%   Output: r, a column vector.
%   Errors: ricemath:extreme:<kind name>, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    r = ricemath_extreme_call('gev_log_likelihood', data, loc, scale, shape);
end
