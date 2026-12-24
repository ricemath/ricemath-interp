namespace RiceMath.Interp;

/// <summary>End condition of a B-spline interpolation.</summary>
public enum BsplineEnd
{
    NotAKnot = 0,
    Natural = 1,
    Clamped = 2,
}

/// <summary>Result of a smoothing spline (f64): fitted values and slopes at the knots, lambda, effective degrees of freedom and squared error.</summary>
public sealed record SmoothingFit(double[] Fit, double[] Slopes, double Lambda, double Edf, double Sse);

/// <summary>Result of a smoothing spline (f32).</summary>
public sealed record SmoothingFitF32(float[] Fit, float[] Slopes, float Lambda, float Edf, float Sse);
