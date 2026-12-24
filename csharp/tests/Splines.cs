using System.Globalization;
using RiceMath.Interp;

// Replay of tests/bspline_data and tests/smoothing_data through the C# binding, one invalid input for each group.
internal static class Splines
{
    private static double[] List(string s) => s.Length == 0 ? [] : s.Split(';').Select(v => double.Parse(v, CultureInfo.InvariantCulture)).ToArray();

    private static IEnumerable<string[]> Rows(string path, string kind) =>
        File.ReadLines(path).Where(l => !l.StartsWith('#')).Select(l => l.Split('\t')).Where(r => r[0] == kind);

    private static bool Near(double got, double want, double scale, double kEps) =>
        Math.Abs(got - want) <= kEps * 2.220446049250313e-16 * Math.Max(scale, 1.0);

    internal static void Run(string dir)
    {
        string bs = Path.Combine(dir, "bspline_data", "bspline.tsv");
        string sm = Path.Combine(dir, "smoothing_data", "smoothing.tsv");
        foreach (string[] r in Rows(bs, "value"))
        {
            int k = int.Parse(r[1], CultureInfo.InvariantCulture);
            double[] t = List(r[2]), c = List(r[3]);
            double x = double.Parse(r[4], CultureInfo.InvariantCulture);
            int order = int.Parse(r[5], CultureInfo.InvariantCulture);
            double want = double.Parse(r[6], CultureInfo.InvariantCulture);
            double scale = c.Select(Math.Abs).DefaultIfEmpty(0).Max() * Math.Pow(16, order);
            Tests.Ok(Near(Interp.BsplineDerivative(t, c, k, x, order, Extrapolate.Error), want, scale, 256), "bspline value row");
        }

        foreach (string[] r in Rows(bs, "integral"))
        {
            int k = int.Parse(r[1], CultureInfo.InvariantCulture);
            double[] t = List(r[2]), c = List(r[3]), ab = List(r[4]);
            double want = double.Parse(r[6], CultureInfo.InvariantCulture);
            double scale = c.Select(Math.Abs).DefaultIfEmpty(0).Max();
            Tests.Ok(Near(Interp.BsplineIntegral(t, c, k, ab[0], ab[1]), want, scale, 256), "bspline integral row");
        }

        foreach (string[] r in Rows(sm, "lam"))
        {
            double[] x = List(r[2]), y = List(r[3]), w = List(r[4]);
            double lambda = double.Parse(r[5], CultureInfo.InvariantCulture);
            SmoothingFit f = Interp.SmoothingSplineLambda(x, y, w.Length == 0 ? null : w, lambda);
            double scale = y.Select(Math.Abs).Max();
            double[] want = List(r[6]);
            for (int i = 0; i < want.Length; i++)
            {
                Tests.Ok(Near(f.Fit[i], want[i], scale, 4096), "smoothing fit row");
            }

            Tests.Ok(Near(f.Edf, double.Parse(r[7], CultureInfo.InvariantCulture), x.Length, 4096), "smoothing edf row");
        }

        double[] px = [0, 1, 2, 3, 4], py = [1, 3, 2, 5, 4];
        (double[] t2, double[] c2) = Interp.BsplineInterpolate(px, py, 3);
        for (int i = 0; i < px.Length; i++)
        {
            Tests.Ok(Math.Abs(Interp.BsplineValue(t2, c2, 3, px[i]) - py[i]) < 1e-12, "interpolation passes through the points");
        }

        Tests.Ok(Interp.BsplineValue([0.0, 0.0, 1.0, 1.0], [0.0, 1.0], 1, 0.25) == 0.25, "page example");
        Tests.Ok(Interp.BsplineValue([0f, 0f, 1f, 1f], [0f, 1f], 1, 0.25f) == 0.25f, "page example f32");
        InterpException e = Tests.Throws(() => Interp.BsplineValue([0.0, 0.0, 1.0, 1.0], [0.0, 1.0], 1, 5.0));
        Tests.Ok(e.Kind == ErrorKind.OutsideGrid, "x outside the knots");
        e = Tests.Throws(() => Interp.SmoothingSplineLambda(px, py, null, -1.0));
        Tests.Ok(e.Kind == ErrorKind.InvalidInput, "negative lambda");
        e = Tests.Throws(() => Interp.BsplineValue([0.0, 0.0, 1.0, 1.0], [0.0, 1.0], 9, 0.5));
        Tests.Ok(e.Kind == ErrorKind.InvalidInput, "degree above 7");
    }
}
