using System.Globalization;
using RiceMath.Interp;

// Replay of tests/ndgrid_data and tests/scattered_data through the C# binding, one invalid input for each group.
internal static class Grids
{
    private static double[] List(string s) => s.Split(';').Select(v => double.Parse(v, CultureInfo.InvariantCulture)).ToArray();

    private static IEnumerable<string[]> Rows(string path) =>
        File.ReadLines(path).Where(l => !l.StartsWith('#')).Select(l => l.Split('\t'));

    private static double Scale(double[] z) => 1.0 + (z.Select(Math.Abs).Max() * 16.0);

    internal static void Run(string dir, string page)
    {
        foreach (string[] r in Rows(Path.Combine(dir, "ndgrid_data", "ndgrid.tsv")))
        {
            double[][] axes = r[1].Split('|').Select(List).ToArray();
            double[] z = List(r[2]), p = List(r[3]), want = List(r[4]);
            double tol = 1e-13 * Scale(z);
            switch (r[0])
            {
                case "linear":
                    (double v, double[] g) = Interp.LinearNdGrad(axes, z, p);
                    Tests.Ok(Math.Abs(v - want[0]) <= tol, "linear value");
                    Tests.Ok(Enumerable.Range(0, g.Length).All(k => Math.Abs(g[k] - want[1 + k]) <= tol * 8), "linear gradient");
                    Tests.Ok(Math.Abs(Interp.LinearNd(axes, z, p) - want[0]) <= tol, "linear value only");
                    break;
                case "nearest":
                    Tests.Ok(Interp.NearestNd(axes, z, p) == want[0], "nearest value");
                    break;
                case "cubic3":
                    double[] s = Interp.TricubicSlopes(axes[0], axes[1], axes[2], z);
                    double[] o = Interp.Tricubic(axes[0], axes[1], axes[2], z, s, p);
                    Tests.Ok(Enumerable.Range(0, 4).All(k => Math.Abs(o[k] - want[k]) <= 1e-11 * Scale(z)), "tricubic row");
                    break;
            }
        }

        string[] names = ["thin_plate", "cubic", "gaussian", "multiquadric"];
        foreach (string[] r in Rows(Path.Combine(dir, "scattered_data", "scattered.tsv")))
        {
            int dim = int.Parse(r[2], CultureInfo.InvariantCulture);
            double[] pts = r[5].Split('|').SelectMany(List).ToArray(), y = List(r[6]), q = List(r[7]);
            double want = double.Parse(r[8], CultureInfo.InvariantCulture);
            if (r[0] == "rbf")
            {
                var kernel = (RbfKernel)Array.IndexOf(names, r[1]);
                double shape = double.Parse(r[3], CultureInfo.InvariantCulture), smooth = double.Parse(r[4], CultureInfo.InvariantCulture);
                (double[] coef, _) = Interp.RbfFit(kernel, dim, pts, y, shape, smooth);
                double got = Interp.RbfValue(kernel, dim, pts, coef, shape, q);
                Tests.Ok(Math.Abs(got - want) / (1 + Math.Abs(want)) < 1e-8, "rbf row " + r[1]);
            }
            else
            {
                double got = Interp.IdwValue(dim, pts, y, uint.Parse(r[4], CultureInfo.InvariantCulture), q);
                Tests.Ok(Math.Abs(got - want) <= 1e-13 * (1 + Math.Abs(want)), "idw row");
            }
        }

        // The example of the page.
        double[][] ex = [[0.0, 1.0], [0.0, 2.0]];
        Tests.Ok(Interp.LinearNd(ex, [0.0, 1.0, 2.0, 3.0], [0.5, 1.0]) == 1.5, "page example value");
        Tests.Ok(File.ReadAllText(page).Contains("The output is `1.5`.", StringComparison.Ordinal), "page example output");

        // float forms
        float[][] exf = [[0f, 1f], [0f, 2f]];
        Tests.Ok(Math.Abs(Interp.LinearNd(exf, [0f, 1f, 2f, 3f], [0.5f, 1f]) - 1.5f) < 1e-6f, "float linear");
        float[] pf = [0f, 1f, 1f];
        Tests.Ok(Math.Abs(Interp.IdwValue(1, pf, [1f, 2f, 3f], 2, [0.5f]) - 2f) < 1e-5f, "float idw");

        // One invalid input for each group: a point outside the grid, and a power of 0.
        InterpException e = Throws(() => Interp.LinearNd(ex, [0.0, 1.0, 2.0, 3.0], [5.0, 1.0]));
        Tests.Ok(e.Kind == ErrorKind.OutsideGrid, "outside the grid: " + e.Kind);
        e = Throws(() => Interp.IdwValue(1, [0.0, 1.0, 2.0], [1.0, 2.0, 3.0], 0, [0.5]));
        Tests.Ok(e.Kind == ErrorKind.InvalidInput, "power 0: " + e.Kind);
    }

    private static InterpException Throws(Action a)
    {
        try
        {
            a();
        }
        catch (InterpException e)
        {
            return e;
        }

        throw new InvalidOperationException("no exception");
    }
}
