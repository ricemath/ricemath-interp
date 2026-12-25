namespace RiceMath.Interp;

public static unsafe partial class Interp
{
    /// <summary>Fit an AAA rational approximation to the samples (z, f). The result holds the support points, their values and the weights, one after the other (3 * m numbers).</summary>
    public static double[] AaaFit(ReadOnlySpan<double> z, ReadOnlySpan<double> f, double tolerance, int maxDegree)
    {
        SameLength(z.Length, f.Length, "f");
        int deg = Math.Max(maxDegree, 0);
        double[] result = Out(3 * deg);
        double[] work = Out((int)Native.rm_interp_aaa_work_len((nuint)z.Length, (nuint)deg));
        nuint m = 0;
        ErrorDetail det;
        int s;
        fixed (double* pz = P(z), pf = P(f), pr = result, pw = work)
        {
            s = Native.rm_interp_aaa_fit(pz, pf, (nuint)z.Length, tolerance, (nuint)maxDegree, pr, (nuint)(3 * deg), pw, (nuint)work.Length, &m, &det);
        }

        Fail(s, det);
        return result[..(3 * (int)m)];
    }

    /// <summary>The value at x of an AAA fit made by AaaFit.</summary>
    public static double AaaEval(ReadOnlySpan<double> fit, double x)
    {
        double v;
        ErrorDetail det;
        int s;
        fixed (double* pf = P(fit))
        {
            s = Native.rm_interp_aaa_eval(pf, (nuint)fit.Length, x, &v, &det);
        }

        Fail(s, det);
        return v;
    }

    /// <summary>Fit an AAA rational approximation to the samples (z, f). The result holds the support points, their values and the weights, one after the other (3 * m numbers).</summary>
    public static float[] AaaFit(ReadOnlySpan<float> z, ReadOnlySpan<float> f, float tolerance, int maxDegree)
    {
        SameLength(z.Length, f.Length, "f");
        int deg = Math.Max(maxDegree, 0);
        float[] result = OutF32(3 * deg);
        float[] work = OutF32((int)Native.rm_interp_aaa_work_len((nuint)z.Length, (nuint)deg));
        nuint m = 0;
        ErrorDetail det;
        int s;
        fixed (float* pz = P(z), pf = P(f), pr = result, pw = work)
        {
            s = Native.rm_interp_aaa_fit_f32(pz, pf, (nuint)z.Length, tolerance, (nuint)maxDegree, pr, (nuint)(3 * deg), pw, (nuint)work.Length, &m, &det);
        }

        Fail(s, det);
        return result[..(3 * (int)m)];
    }

    /// <summary>The value at x of an AAA fit made by AaaFit.</summary>
    public static float AaaEval(ReadOnlySpan<float> fit, float x)
    {
        float v;
        ErrorDetail det;
        int s;
        fixed (float* pf = P(fit))
        {
            s = Native.rm_interp_aaa_eval_f32(pf, (nuint)fit.Length, x, &v, &det);
        }

        Fail(s, det);
        return v;
    }
}
