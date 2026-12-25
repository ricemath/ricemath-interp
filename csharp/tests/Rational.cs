using RiceMath.Interp;

// The Floater-Hormann functions through the C# binding: the exact cubic of the Rust tests (value 1e-11, derivative 1e-9), the float form, invalid inputs.
internal static class Rational
{
    private static readonly double[] X = [0.0, 0.3, 0.5, 1.1, 1.4, 2.0, 2.7];

    private static double P(double t) => 1.0 - 2.0 * t + 0.5 * t * t - t * t * t;

    private static double Dp(double t) => -2.0 + t - 3.0 * t * t;

    internal static void Run()
    {
        double[] y = X.Select(P).ToArray();
        double[] w = Interp.FloaterHormannWeights(X, 3);
        foreach (double t in new[] { 0.1, 0.77, 1.25, 1.9, 2.4 })
        {
            Tests.Ok(Math.Abs(Interp.BarycentricRationalEval(X, y, w, t, Extrapolate.Error) - P(t)) < 1e-11, "rational value");
            Tests.Ok(Math.Abs(Interp.BarycentricRationalDerivative(X, y, w, t, Extrapolate.Error) - Dp(t)) < 1e-9, "rational derivative");
            Tests.Ok(Math.Abs(Interp.FloaterHormann(X, y, 3, t, Extrapolate.Error) - P(t)) < 1e-11, "rational one call");
        }

        float[] xf = X.Select(v => (float)v).ToArray(), yf = y.Select(v => (float)v).ToArray();
        float[] wf = Interp.FloaterHormannWeights(xf, 3);
        Tests.Ok(Math.Abs(Interp.BarycentricRationalEval(xf, yf, wf, 1.25f, Extrapolate.Error) - P(1.25)) < 1e-3, "rational f32 value");
        Tests.Ok(Math.Abs(Interp.FloaterHormann(xf, yf, 3, 1.25f, Extrapolate.Error) - P(1.25)) < 1e-3, "rational f32 one call");
        Tests.Ok(Math.Abs(Interp.BarycentricRationalDerivative(xf, yf, wf, 1.25f, Extrapolate.Error) - Dp(1.25)) < 1e-2, "rational f32 derivative");
        Tests.Ok(Math.Abs(Interp.FloaterHormann(X, y, 3, 9.0, Extrapolate.EndPiece) - P(9.0)) < 1e-6, "formula past the ends");
        InterpException e = Tests.Throws(() => Interp.FloaterHormann(X, y, 3, 9.0, Extrapolate.Error));
        Tests.Ok(e.Kind == ErrorKind.OutsideGrid, "t outside the nodes");
        e = Tests.Throws(() => Interp.FloaterHormannWeights(X, 7));
        Tests.Ok(e.Kind == ErrorKind.InvalidInput || e.Kind == ErrorKind.OutOfRange, "d too large");
    }
}
