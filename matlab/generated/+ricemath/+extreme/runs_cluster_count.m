function [r, err] = runs_cluster_count(data, threshold, run)
%RUNS_CLUSTER_COUNT The runs cluster count result.
%   r = ricemath.extreme.runs_cluster_count(data, threshold, run)
%   [r, err] = ricemath.extreme.runs_cluster_count(data, threshold, run)
%
%   Inputs: real vectors for data/cov; all other arguments are scalars.
%   cov has 9 elements row by row; data may be a row or column vector.
%   A single input calls the single precision export and gives single.
%     data  (see the C header)
%     threshold  (data units)
%     run  (see the C header)
%   Output: r, a column vector.
%   Errors: one output throws ricemath:extreme:<kind name> with the error detail text.
%   Two outputs never throw for a C status: r is [] and err holds the detail.
%
%   Copyright (c) 2026 Kevin J. Rice
    [r, err] = ricemath_extreme_call(nargout, 'runs_cluster_count', data, threshold, run);
end
