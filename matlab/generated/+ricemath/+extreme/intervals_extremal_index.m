function r = intervals_extremal_index(data, threshold)
%INTERVALS_EXTREMAL_INDEX The intervals extremal index result.
%   r = ricemath.extreme.intervals_extremal_index(data, threshold)
%
%   Inputs: real vectors for data/cov; all other arguments are scalars.
%   cov has 9 elements row by row; data may be a row or column vector.
%   A single input calls the single precision export and gives single.
%     data  (see the C header)
%     threshold  (data units)
%   Output: r, a column vector.
%   Errors: ricemath:extreme:<kind name>, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    r = ricemath_extreme_call('intervals_extremal_index', data, threshold);
end
