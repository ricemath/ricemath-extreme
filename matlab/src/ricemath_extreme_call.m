function [r, err] = ricemath_extreme_call(nout, name, varargin)
    % RICEMATH_EXTREME_CALL Call one function of the MEX gateway with checked arguments.
    %   r = ricemath_extreme_call(nargout, name, a1, a2, ...)
    %   [r, err] = ricemath_extreme_call(nargout, name, a1, a2, ...)
    %
    %   All arguments must be real numeric arrays. They are cast to single when any is
    %   single, else to double. The gateway broadcasts them and keeps the input shape.
    %   One output throws ricemath:extreme:<kind name> on a C status. Two outputs never
    %   throw for a C status: r is [] and err holds status, kind_name, message and the
    %   detail fields that are set; err is [] on success.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    cls = arg_class(varargin);
    for k = 1:numel(varargin)
        a = varargin{k};
        if isstruct(a)
            continue
        end
        if ~(isnumeric(a) || islogical(a)) || ~isreal(a) || issparse(a)
            error('ricemath:extreme:invalid_input', 'argument %d must be a real array', k);
        end
        if ~isa(a, cls)
            varargin{k} = cast(a, cls);
        end
    end
    [r, err] = ricemath_extreme_mex(name, varargin{:});
    if isempty(err)
        err = [];
        return
    end
    kinds = {'invalid_input', 'no_value', 'no_convergence', 'null_pointer', 'panic', ...
             'unknown_error'};
    kind = mod(err.status, 256);
    if kind >= 1 && kind <= numel(kinds)
        err.kind_name = kinds{kind};
    else
        err.kind_name = 'unknown_error';
    end
    err.message = display_text(err);
    if nout < 2
        error(['ricemath:extreme:' err.kind_name], '%s', err.message);
    end
end

function cls = arg_class(args)
    % Class for the gateway call: single only when no struct is present and any input is single.
    cls = 'double';
    for k = 1:numel(args)
        if isstruct(args{k})
            cls = 'double';
            return
        end
        if isa(args{k}, 'single')
            cls = 'single';
        end
    end
end

function text = display_text(err)
    % The words of the Rust Display text; a number is the shortest %.17g text that reads back.
    switch err.kind_name
        case 'invalid_input'
            text = sprintf('invalid input %s: %s', err.field, err.reason);
        case 'no_value'
            text = ['no value: ' err.reason];
        case 'no_convergence'
            text = ['no convergence: ' err.reason];
        otherwise
            text = [strrep(err.kind_name, '_', ' ') ': ' err.reason];
    end
    names = {'expected', 'found', 'index', 'expected_value', 'found_value'};
    for k = 1:numel(names)
        if isfield(err, names{k})
            text = sprintf('%s; %s %s', text, names{k}, shortest(err.(names{k})));
        end
    end
end

function text = shortest(value)
    % The shortest %.15g to %.17g text that reads back the same value.
    for digits = 15:17
        text = sprintf('%.*g', digits, value);
        if str2double(text) == value
            return
        end
    end
end
