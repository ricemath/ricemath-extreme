function r = runs_cluster_count(data, threshold, run)
%RUNS_CLUSTER_COUNT The runs cluster count result.
%   r = ricemath.extreme.runs_cluster_count(data, threshold, run)
%
%   Inputs: real vectors for data/cov; all other arguments are scalars.
%   cov has 9 elements row by row; data may be a row or column vector.
%   A single input calls the single precision export and gives single.
%     data  (see the C header)
%     threshold  (data units)
%     run  (see the C header)
%   Output: r, a column vector.
%   Errors: ricemath:extreme:<kind name>, with the error detail text.
%
%   Copyright (c) 2026 Kevin J. Rice
    r = ricemath_extreme_call('runs_cluster_count', data, threshold, run);
end
