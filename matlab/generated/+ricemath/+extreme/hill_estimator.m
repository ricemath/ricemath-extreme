function r = hill_estimator(data, k)
%HILL_ESTIMATOR The hill estimator result.
%   r = ricemath.extreme.hill_estimator(data, k)
%
%   Inputs: real vectors for data/cov; all other arguments are scalars.
%   cov has 9 elements row by row; data may be a row or column vector.
%   A single input calls the single precision export and gives single.
%     data  (see the C header)
%     k  (see the C header)
%   Output: r, a column vector.
%   Errors: ricemath:extreme:<kind name>, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    r = ricemath_extreme_call('hill_estimator', data, k);
end
