function out = ricemath_interp_call(name, varargin)
    % RICEMATH_INTERP_CALL Call one function of the C library through the MEX gateway.
    %   out = ricemath_interp_call(name, arg1, ...) checks the inputs (real floating-point
    %   arrays), calls ricemath_interp_mex in double, or in single when any input is
    %   single, and gives single results for single input.
    %
    %   Errors: ricemath:interp:invalid_input for a bad input; the gateway throws the
    %   ricemath:interp:<kind> identifiers of the C status.
    %
    %   Copyright (c) 2026 Kevin J. Rice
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
    out = ricemath_interp_mex(name, use_single, args{:});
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
