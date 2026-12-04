function r = gev_observed_information(data, loc, scale, shape)
%GEV_OBSERVED_INFORMATION The GEV observed information, 9 values row by row in loc, scale, shape order.
%   r = ricemath.extreme.gev_observed_information(data, loc, scale, shape)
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
    r = ricemath_extreme_call('gev_observed_information', data, loc, scale, shape);
end
