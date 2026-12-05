function [r, err] = pickands_estimator(data, k)
%PICKANDS_ESTIMATOR The pickands estimator result.
%   r = ricemath.extreme.pickands_estimator(data, k)
%   [r, err] = ricemath.extreme.pickands_estimator(data, k)
%
%   Inputs: real vectors for data/cov; all other arguments are scalars.
%   cov has 9 elements row by row; data may be a row or column vector.
%   A single input calls the single precision export and gives single.
%     data  (see the C header)
%     k  (see the C header)
%   Output: r, a column vector.
%   Errors: one output throws ricemath:extreme:<kind name> with the error detail text.
%   Two outputs never throw for a C status: r is [] and err holds the detail.
%
%   Copyright (c) 2026 Kevin J. Rice
    [r, err] = ricemath_extreme_call(nargout, 'pickands_estimator', data, k);
end
