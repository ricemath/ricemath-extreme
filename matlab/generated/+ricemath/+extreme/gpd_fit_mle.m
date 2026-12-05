function [r, err] = gpd_fit_mle(data, threshold)
%GPD_FIT_MLE The maximum likelihood GPD fit with threshold and scale in data units and unitless shape.
%   r = ricemath.extreme.gpd_fit_mle(data, threshold)
%   [r, err] = ricemath.extreme.gpd_fit_mle(data, threshold)
%
%   Inputs: real vectors for data/cov; all other arguments are scalars.
%   cov has 9 elements row by row; data may be a row or column vector.
%   A single input calls the single precision export and gives single.
%     data  (see the C header)
%     threshold  (data units)
%   Output: struct r with the fields loc, scale, shape.
%   Errors: one output throws ricemath:extreme:<kind name> with the error detail text.
%   Two outputs never throw for a C status: r is [] and err holds the detail.
%
%   Copyright (c) 2026 Kevin J. Rice
    [r, err] = ricemath_extreme_call(nargout, 'gpd_fit_mle', data, threshold);
end
