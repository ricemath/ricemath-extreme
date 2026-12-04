function r = sample_l_moments(data)
%SAMPLE_L_MOMENTS The sample L-moments in data units and unitless L-skewness.
%   r = ricemath.extreme.sample_l_moments(data)
%
%   Inputs: real vectors for data/cov; all other arguments are scalars.
%   cov has 9 elements row by row; data may be a row or column vector.
%   A single input calls the single precision export and gives single.
%     data  (see the C header)
%   Output: struct r with the fields l1, l2, l3, t3.
%   Errors: ricemath:extreme:<kind name>, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    r = ricemath_extreme_call('sample_l_moments', data);
end
