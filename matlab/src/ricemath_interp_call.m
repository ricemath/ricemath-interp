function [out, err] = ricemath_interp_call(name, varargin)
    % RICEMATH_INTERP_CALL Call one function of the C library through the MEX gateway.
    %   out = ricemath_interp_call(name, arg1, ...) checks the inputs (real floating-point
    %   arrays), calls ricemath_interp_mex in double, or in single when any input is
    %   single, and gives single results for single input.
    %
    %   [out, err] returns [] and the C error details for a C failure; err is []
    %   on success. With one output, a C failure throws ricemath:interp:<kind>
    %   with the Rust Display message. Invalid MATLAB array types throw invalid_input.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    err = [];
    if isempty(varargin)
        out = ricemath_interp_mex(name);
        return
    end
    use_single = false;
    args = varargin;
    for k = 1:numel(args)
        a = args{k};
        if ~(isfloat(a) || islogical(a)) || ~isreal(a) || issparse(a)
            error('ricemath:interp:invalid_input', ...
                  'argument %d must be a real floating-point array', k);
        end
        use_single = use_single || isa(a, 'single');
        args{k} = double(a);
    end
    [out, err] = ricemath_interp_mex(name, use_single, args{:});
    if ~isempty(err)
        if nargout < 2
            error(['ricemath:interp:' err.kind_name], '%s', err.message);
        end
        return
    end
    if use_single
        if isstruct(out)
            names = fieldnames(out);
            for k = 1:numel(names)
                out.(names{k}) = single(out.(names{k}));
            end
        else
            out = single(out);
        end
    end
end
