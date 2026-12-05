function [r, err] = gev_fit_mle(data)
%GEV_FIT_MLE The maximum likelihood GEV fit with location and scale in data units and unitless shape.
%   r = ricemath.extreme.gev_fit_mle(data)
%   [r, err] = ricemath.extreme.gev_fit_mle(data)
%
%   Inputs: real vectors for data/cov; all other arguments are scalars.
%   cov has 9 elements row by row; data may be a row or column vector.
%   A single input calls the single precision export and gives single.
%     data  (see the C header)
%   Output: struct r with the fields loc, scale, shape.
%   Errors: one output throws ricemath:extreme:<kind name> with the error detail text.
%   Two outputs never throw for a C status: r is [] and err holds the detail.
%
%   Copyright (c) 2026 Kevin J. Rice
    [r, err] = ricemath_extreme_call(nargout, 'gev_fit_mle', data);
end
