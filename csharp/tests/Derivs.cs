using System.Globalization;
using RiceMath.Interp;

// Replays the reference files of the weights with the tolerance of the Rust tests, and tests invalid input.
internal static class Derivs
{
    private static double[] List(string s) => s.Split(';').Select(p => double.Parse(p, CultureInfo.InvariantCulture)).ToArray();

    private static IEnumerable<string[]> Rows(string file) =>
        File.ReadAllLines(file).Where(l => !l.StartsWith('#') && l.Length > 0).Select(l => l.Split('\t'));

    internal static void Run(string tests)
    {
        int n = 0;
        foreach (string[] f in Rows(Path.Combine(tests, "fd_weights_data/fd_weights.tsv")))
        {
            double[] want = List(f[4]);
            double[] got = Interp.FdWeights(double.Parse(f[1], CultureInfo.InvariantCulture), List(f[2]), int.Parse(f[3], CultureInfo.InvariantCulture));
            double scale = want.Max(Math.Abs);
            for (int i = 0; i < want.Length; i++)
            {
                Tests.Ok(Math.Abs(got[i] - want[i]) <= 1e-12 * scale, "fd case " + n + " weight " + i);
            }

            n++;
        }

        Tests.Ok(n == 100, "100 fd cases, got " + n);
        n = 0;
        foreach (string[] f in Rows(Path.Combine(tests, "uncertain_data/weights.tsv")))
        {
            double[] vals = f[1] == "-" ? [] : List(f[1]);
            double[] x = List(f[2]);
            double xq = double.Parse(f[3], CultureInfo.InvariantCulture);
            double[] want = List(f[4]);
            double[] got;
            if (f[0] == "linear")
            {
                got = Interp.InfluenceWeightsLinear(x, xq);
            }
            else
            {
                End end = f[0] switch
                {
                    "not_a_knot" => End.NotAKnot(),
                    "natural" => End.Natural(),
                    "clamped" => End.Clamped(vals[0], vals[1]),
                    _ => End.SecondDerivative(vals[0], vals[1]),
                };
                got = Interp.InfluenceWeightsCubic(x, end, xq);
            }

            for (int i = 0; i < want.Length; i++)
            {
                Tests.Ok(Math.Abs(got[i] - want[i]) <= 1e-12 * (1 + Math.Abs(want[i])), "influence case " + n + " weight " + i);
            }

            n++;
        }

        Tests.Ok(n == 60, "60 influence cases, got " + n);
        (double v, double u) = Interp.LinearU([0.0, 1.0], [10.0, 20.0], [0.2, 0.2], 0.5);
        Tests.Ok(v == 15.0 && Math.Abs(u - 0.1414213562373095) < 1e-15, "LinearU hand case");
        (float dv, _) = Interp.DerivativeAtU([0f, 1f, 2f], [0f, 1f, 4f], [0.1f, 0.1f, 0.1f], 1f, 1, 3);
        Tests.Ok(Math.Abs(dv - 2.0) < 1e-5, "float DerivativeAtU");
        double[] st = Interp.FdStencilUniform(1, 2, 0);
        Tests.Ok(st.Length == 3 && st[0] == -0.5 && st[2] == 0.5, "central stencil");
        (double pv, _, _) = Interp.PchipU([0.0, 1.0, 2.0], [0.0, 1.0, 4.0], [0.1, 0.1, 0.1], 1.0);
        Tests.Ok(Math.Abs(pv - 1.0) < 1e-12, "PchipU at a knot");
        InterpException e = Tests.Throws(() => Interp.DerivativeSampled([0.0, 1.0, 1.0], [0.0, 1.0, 2.0], 1, 2));
        Tests.Ok(e.Kind == ErrorKind.NotIncreasing, "equal x " + e.Kind);
        e = Tests.Throws(() => Interp.FdStencilUniform(1, 2, 7));
        Tests.Ok(e.Kind == ErrorKind.InvalidInput, "bad stencil kind " + e.Kind);
    }
}
