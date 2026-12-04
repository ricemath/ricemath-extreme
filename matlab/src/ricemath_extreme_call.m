function r = ricemath_extreme_call(name, varargin)
    % RICEMATH_EXTREME_CALL Call one function of the MEX gateway with checked arguments.
    %   r = ricemath_extreme_call(name, a1, a2, ...)
    %
    %   All arguments must be real numeric arrays. They are cast to single when any is
    %   single, else to double. The gateway broadcasts them and keeps the input shape.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    cls = 'double';
    for k = 1:numel(varargin)
        if isa(varargin{k}, 'single')
            cls = 'single';
        end
    end
    for k = 1:numel(varargin)
        a = varargin{k};
        if ~(isnumeric(a) || islogical(a)) || ~isreal(a) || issparse(a)
            error('ricemath:extreme:invalid_input', 'argument %d must be a real array', k);
        end
        varargin{k} = cast(a, cls);
    end
    r = ricemath_extreme_mex(name, varargin{:});
end
