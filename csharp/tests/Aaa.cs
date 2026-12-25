using System.Globalization;
using RiceMath.Interp;

// The AAA functions through the C# binding: a replay of tests/aaa_data/aaa.tsv, the float form and invalid inputs.
internal static class Aaa
{
    private static double[] List(string s) => s.Split(';').Select(v => double.Parse(v, CultureInfo.InvariantCulture)).ToArray();

    internal static void Run(string tests)
    {
        int n = 0;
        foreach (string line in File.ReadLines(Path.Combine(tests, "aaa_data/aaa.tsv")))
        {
            if (line.StartsWith('#') || line.Length == 0)
            {
                continue;
            }

            string[] c = line.Split('\t');
            double[] z = List(c[3]), f = List(c[4]), q = List(c[5]), e = List(c[6]);
            double[] fit = Interp.AaaFit(z, f, double.Parse(c[1], CultureInfo.InvariantCulture), int.Parse(c[2], CultureInfo.InvariantCulture));
            Tests.Ok(fit.Length > 0 && fit.Length % 3 == 0, c[0] + " fit length");
            double tol = c[0] == "rational33" ? 1e-12 : 1e-8;
            for (int i = 0; i < q.Length; i++)
            {
                Tests.Ok(Math.Abs(Interp.AaaEval(fit, q[i]) - e[i]) / Math.Max(Math.Abs(e[i]), 1.0) < tol, c[0] + " value " + i);
            }

            if (c[0] == "rational33")
            {
                Tests.Ok(fit.Length == 12, "rational33 has 4 support points");
                float[] ff = Interp.AaaFit(z.Select(v => (float)v).ToArray(), f.Select(v => (float)v).ToArray(), 1e-5f, int.Parse(c[2], CultureInfo.InvariantCulture));
                Tests.Ok(Math.Abs(Interp.AaaEval(ff, (float)q[0]) - e[0]) / Math.Max(Math.Abs(e[0]), 1.0) < 1e-2, "aaa f32 value");
            }

            n++;
        }

        Tests.Ok(n > 0, "aaa cases");
        InterpException ex = Tests.Throws(() => Interp.AaaFit(new double[] { 0, 1, 1, 2 }, new double[] { 1, 2, 3, 4 }, 1e-8, 4));
        Tests.Ok(ex.Message.Length > 0, "repeated point");
        ex = Tests.Throws(() => Interp.AaaFit(new double[] { 0, 1, 2, 3 }, new double[] { 1, 2, 3 }, 1e-8, 4));
        Tests.Ok(ex.Kind == ErrorKind.LengthMismatch, "length mismatch");
    }
}
