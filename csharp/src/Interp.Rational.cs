namespace RiceMath.Interp;

public static unsafe partial class Interp
{
    /// <summary>The Floater-Hormann weights of blending degree d for the nodes x.</summary>
    public static double[] FloaterHormannWeights(ReadOnlySpan<double> x, int d)
    {
        double[] w = Out(x.Length);
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), pw = w)
        {
            s = Native.rm_interp_floater_hormann_weights(px, (nuint)x.Length, (nuint)d, pw, &det);
        }

        Fail(s, det);
        return w[..x.Length];
    }

    /// <summary>The value at t of the rational interpolant with the weights w.</summary>
    public static double BarycentricRationalEval(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> w, double t, Extrapolate extrapolate)
    {
        double v;
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pw = P(w))
        {
            s = Native.rm_interp_barycentric_rational_eval(px, py, pw, (nuint)x.Length, t, (int)extrapolate, &v, &det);
        }

        Fail(s, det);
        return v;
    }

    /// <summary>The first derivative at t of the rational interpolant with the weights w.</summary>
    public static double BarycentricRationalDerivative(ReadOnlySpan<double> x, ReadOnlySpan<double> y, ReadOnlySpan<double> w, double t, Extrapolate extrapolate)
    {
        double v;
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pw = P(w))
        {
            s = Native.rm_interp_barycentric_rational_derivative(px, py, pw, (nuint)x.Length, t, (int)extrapolate, &v, &det);
        }

        Fail(s, det);
        return v;
    }

    /// <summary>The Floater-Hormann interpolant of blending degree d at t: weights and value in one call.</summary>
    public static double FloaterHormann(ReadOnlySpan<double> x, ReadOnlySpan<double> y, int d, double t, Extrapolate extrapolate)
    {
        double[] w = Out(x.Length);
        double v;
        ErrorDetail det;
        int s;
        fixed (double* px = P(x), py = P(y), pw = w)
        {
            s = Native.rm_interp_floater_hormann(px, py, (nuint)x.Length, (nuint)d, pw, t, (int)extrapolate, &v, &det);
        }

        Fail(s, det);
        return v;
    }

    /// <summary>The Floater-Hormann weights of blending degree d for the nodes x.</summary>
    public static float[] FloaterHormannWeights(ReadOnlySpan<float> x, int d)
    {
        float[] w = OutF32(x.Length);
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), pw = w)
        {
            s = Native.rm_interp_floater_hormann_weights_f32(px, (nuint)x.Length, (nuint)d, pw, &det);
        }

        Fail(s, det);
        return w[..x.Length];
    }

    /// <summary>The value at t of the rational interpolant with the weights w.</summary>
    public static float BarycentricRationalEval(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> w, float t, Extrapolate extrapolate)
    {
        float v;
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pw = P(w))
        {
            s = Native.rm_interp_barycentric_rational_eval_f32(px, py, pw, (nuint)x.Length, t, (int)extrapolate, &v, &det);
        }

        Fail(s, det);
        return v;
    }

    /// <summary>The first derivative at t of the rational interpolant with the weights w.</summary>
    public static float BarycentricRationalDerivative(ReadOnlySpan<float> x, ReadOnlySpan<float> y, ReadOnlySpan<float> w, float t, Extrapolate extrapolate)
    {
        float v;
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pw = P(w))
        {
            s = Native.rm_interp_barycentric_rational_derivative_f32(px, py, pw, (nuint)x.Length, t, (int)extrapolate, &v, &det);
        }

        Fail(s, det);
        return v;
    }

    /// <summary>The Floater-Hormann interpolant of blending degree d at t: weights and value in one call.</summary>
    public static float FloaterHormann(ReadOnlySpan<float> x, ReadOnlySpan<float> y, int d, float t, Extrapolate extrapolate)
    {
        float[] w = OutF32(x.Length);
        float v;
        ErrorDetail det;
        int s;
        fixed (float* px = P(x), py = P(y), pw = w)
        {
            s = Native.rm_interp_floater_hormann_f32(px, py, (nuint)x.Length, (nuint)d, pw, t, (int)extrapolate, &v, &det);
        }

        Fail(s, det);
        return v;
    }
}
