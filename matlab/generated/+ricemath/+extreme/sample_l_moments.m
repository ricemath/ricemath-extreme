function [r, err] = sample_l_moments(data)
%SAMPLE_L_MOMENTS The sample L-moments in data units and unitless L-skewness.
%   r = ricemath.extreme.sample_l_moments(data)
%   [r, err] = ricemath.extreme.sample_l_moments(data)
%
%   Inputs: real vectors for data/cov; all other arguments are scalars.
%   cov has 9 elements row by row; data may be a row or column vector.
%   A single input calls the single precision export and gives single.
%     data  (see the C header)
%   Output: struct r with the fields l1, l2, l3, t3.
%   Errors: one output throws ricemath:extreme:<kind name> with the error detail text.
%   Two outputs never throw for a C status: r is [] and err holds the detail.
%
%   Copyright (c) 2026 Kevin J. Rice
    [r, err] = ricemath_extreme_call(nargout, 'sample_l_moments', data);
end
