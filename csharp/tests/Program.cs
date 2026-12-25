using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.Interp;

// Console tests of the C# binding. Usage: Tests MODE [ARGS]. The exit code is not zero when a check fails.
//   replay DIR            replay the test files of the repository (f64 and f32)
//   coverage HEADER PAGE  every function of the header has a method or a named reason in the page
//   splines TESTS         replay the B-spline and smoothing-spline files of tests/
//   grids TESTS PAGE      replay the grid and scattered-point files of tests/ and check the page example
//   errors                a rejected input gives an InterpException and the process goes on
//   threads               4 threads call the library at the same time
//   loader                the message of a missing library names the variable and the file
return Tests.Run(args);

internal static class Tests
{
    private static int failures;
    private static int checks;

    internal static int Run(string[] args)
    {
        switch (args.Length > 0 ? args[0] : string.Empty)
        {
            case "replay": Replay.Run(args[1]); break;
            case "coverage": Coverage(args[1], args[2]); break;
            case "splines": Splines.Run(args[1]); break;
            case "rational": Rational.Run(); break;
            case "aaa": Aaa.Run(args[1]); break;
            case "derivs": Derivs.Run(args[1]); break;
            case "grids": Grids.Run(args[1], args[2]); break;
            case "errors": Errors(); break;
            case "threads": Threads(); break;
            case "loader": Loader(); break;
            default:
                Console.Error.WriteLine("usage: Tests replay DIR | coverage HEADER PAGE | errors | threads | loader");
                return 2;
        }

        Console.WriteLine($"{args[0]}: {checks} checks, {failures} failures");
        return failures == 0 ? 0 : 1;
    }

    internal static void Ok(bool condition, string message)
    {
        checks++;
        if (!condition)
        {
            failures++;
            if (failures <= 50)
            {
                Console.Error.WriteLine("FAIL: " + message);
            }
        }
    }

    private static string Pascal(string name) =>
        string.Concat(name.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    private static void Coverage(string header, string page)
    {
        string text = File.ReadAllText(page);
        string tail = text.Contains("## Functions without a method") ? text[text.IndexOf("## Functions without a method", StringComparison.Ordinal)..] : string.Empty;
        MethodInfo[] methods = typeof(Interp).GetMethods(BindingFlags.Public | BindingFlags.Static);
        var rx = new Regex(@"^(?:int32_t|const char \*)\s*(rm_interp_\w+)\(", RegexOptions.Multiline);
        int count = 0;
        foreach (Match m in rx.Matches(File.ReadAllText(header)))
        {
            count++;
            string c = m.Groups[1].Value;
            bool f32 = c.EndsWith("_f32", StringComparison.Ordinal);
            string baseName = c["rm_interp_".Length..];
            if (f32)
            {
                baseName = baseName[..^4];
            }

            string method = Pascal(baseName);
            bool has = methods.Any(mi => mi.Name == method && (!f32 || mi.GetParameters().Any(p => p.ParameterType.ToString().Contains("Single", StringComparison.Ordinal))));
            bool named = new Regex("^- `" + c + "`: \\S.*$", RegexOptions.Multiline).IsMatch(tail);
            Ok(has || named, c + ": no method " + method + " and no reason in the page");
            Ok(!has || text.Contains("`" + method + "`", StringComparison.Ordinal), method + ": not described in the page");
        }

        Ok(count >= 38, "functions found in the header: " + count);
    }

    private static void Errors()
    {
        InterpException e = Assert(() => Interp.PchipSlopes([0.0, 1.0, 1.0], [1.0, 2.0, 3.0]));
        Ok(e.Kind == ErrorKind.NotIncreasing, "kind " + e.Kind);
        Ok(e.Field == "x", "field " + e.Field);
        Ok(e.Index == 2 || e.Index == 1, "index " + e.Index);
        Ok(e.ArgumentPosition >= 0, "position " + e.ArgumentPosition);
        Ok(e.Message.Contains("NotIncreasing", StringComparison.Ordinal), e.Message);
        e = Assert(() => Interp.CheckValues([1.0, double.NaN]));
        Ok(e.Kind == ErrorKind.NotFinite && e.Index == 1, "nan " + e.Kind + " " + e.Index);
        e = Assert(() => Interp.PchipSlopes([0.0], [1.0]));
        Ok(e.Kind == ErrorKind.TooFewPoints, "too few " + e.Kind);
        e = Assert(() => Interp.PchipSlopes([0.0, 1.0], [1.0]));
        Ok(e.Kind == ErrorKind.LengthMismatch && e.Field == "y", "length " + e.Kind);
        e = Assert(() => Interp.LinearEval([0.0, 1.0], [0.0, 1.0], Extrapolate.Error, 2.0));
        Ok(e.Kind == ErrorKind.OutsideGrid, "outside " + e.Kind);
        e = Assert(() => Interp.CheckGrid(ReadOnlySpan<float>.Empty, 2));
        Ok(e.Kind == ErrorKind.TooFewPoints, "empty " + e.Kind);
        Ok(Interp.PchipSlopes([0.0, 1.0, 2.0], [0.0, 1.0, 4.0]).Length == 3, "process goes on");
        Ok(Interp.Version().Length > 0, "version");
    }

    internal static InterpException Throws(Action a) => Assert(a);

    private static InterpException Assert(Action a)
    {
        try
        {
            a();
        }
        catch (InterpException e)
        {
            return e;
        }

        Ok(false, "no exception");
        throw new InvalidOperationException("no exception");
    }

    private static void Threads()
    {
        double[] x = [0, 1, 2, 3, 4];
        double[] y = [0, 1, 8, 27, 64];
        double[] d = Interp.CubicSplineSlopes(x, y, End.NotAKnot());
        double want = Interp.CubicEval(x, y, d, Extrapolate.Error, 2.5).Value;
        try
        {
            // One call before the threads start, so that they do not all load the library at the same time.
            Interp.CheckGrid([0.0, 0.0], 2);
        }
        catch (InterpException)
        {
        }

        var bad = new int[4];
        var ts = Enumerable.Range(0, 4).Select(k => new Thread(() =>
        {
            for (int i = 0; i < 3000; i++)
            {
                double v = Interp.CubicEval(x, y, Interp.CubicSplineSlopes(x, y, End.NotAKnot()), Extrapolate.Error, 2.5).Value;
                if (v != want)
                {
                    bad[k]++;
                }

                try
                {
                    Interp.CheckGrid([0.0, 0.0], 2);
                    bad[k]++;
                }
                catch (InterpException e) when (e.Kind == ErrorKind.NotIncreasing)
                {
                }
            }
        })).ToList();
        ts.ForEach(t => t.Start());
        ts.ForEach(t => t.Join());
        for (int k = 0; k < 4; k++)
        {
            Ok(bad[k] == 0, "thread " + k + " had " + bad[k] + " wrong results");
        }
    }

    private static void Loader()
    {
        var e = Assert2(() => Interp.Version());
        Ok(e.Message.Contains("RICEMATH_INTERP_LIB", StringComparison.Ordinal), "variable not named: " + e.Message);
        Ok(e.Message.Contains("ricemath_interp_capi", StringComparison.Ordinal), "file not named: " + e.Message);
    }

    private static DllNotFoundException Assert2(Action a)
    {
        try
        {
            a();
        }
        catch (DllNotFoundException e)
        {
            return e;
        }

        Ok(false, "the library was loaded");
        throw new InvalidOperationException("loaded");
    }
}

internal static class Replay
{
    private sealed record Row(Dictionary<string, string> C)
    {
        public string this[string k] => C[k];

        public double Num(string k) => Parse(C[k]);

        public bool Has(string k) => C[k] != "-";

        public double[] List(string k) => C[k] == "-" ? [] : C[k].Split(',').Select(Parse).ToArray();
    }

    private static double Parse(string s) => s.ToLowerInvariant() switch
    {
        "nan" => double.NaN,
        "inf" or "+inf" => double.PositiveInfinity,
        "-inf" => double.NegativeInfinity,
        _ => double.Parse(s, CultureInfo.InvariantCulture),
    };

    private static List<Row> Read(string file)
    {
        var rows = new List<Row>();
        string[]? header = null;
        foreach (string line in File.ReadAllLines(file))
        {
            if (line.StartsWith('#') || line.Trim().Length == 0)
            {
                continue;
            }

            string[] cells = line.Split('\t');
            if (header is null)
            {
                header = cells;
                continue;
            }

            rows.Add(new Row(header.Zip(cells).ToDictionary(p => p.First, p => p.Second)));
        }

        return rows;
    }

    private static float[] F(double[] a) => a.Select(v => (float)v).ToArray();

    private static double[] D(float[] a) => a.Select(v => (double)v).ToArray();

    private static End EndOf(string item, double[] extra) => item switch
    {
        "spline_natural" => End.Natural(),
        "spline_clamped" => End.Clamped(extra[0], extra[1]),
        "spline_second" => End.SecondDerivative(extra[0], extra[1]),
        _ => End.NotAKnot(),
    };

    private static double[] Slopes(bool f32, string item, double[] x, double[] y, double[] extra)
    {
        if (item == "hermite")
        {
            if (extra.Length != x.Length)
            {
                throw new FormatException("LengthMismatch");
            }

            return extra;
        }

        End end = EndOf(item, extra);
        if (f32)
        {
            float[] fx = F(x), fy = F(y);
            return D(item switch
            {
                "spline_periodic" => Interp.PeriodicSplineSlopes(fx, fy),
                "pchip" => Interp.PchipSlopes(fx, fy),
                "akima" => Interp.AkimaSlopes(fx, fy),
                "makima" => Interp.MakimaSlopes(fx, fy),
                _ => Interp.CubicSplineSlopes(fx, fy, new End(end.Kind, end.Left, end.Right)),
            });
        }

        return item switch
        {
            "spline_periodic" => Interp.PeriodicSplineSlopes(x, y),
            "pchip" => Interp.PchipSlopes(x, y),
            "akima" => Interp.AkimaSlopes(x, y),
            "makima" => Interp.MakimaSlopes(x, y),
            _ => Interp.CubicSplineSlopes(x, y, end),
        };
    }

    private static string Norm(string s) => s.Replace("_", string.Empty, StringComparison.Ordinal).ToLowerInvariant();

    private static void Run1(string what, Row r, Action body)
    {
        string err = r["error"];
        try
        {
            body();
        }
        catch (InterpException e)
        {
            Matches(what, err, e.Kind.ToString(), e.Field);
            return;
        }
        catch (FormatException e) when (e.Message == "LengthMismatch")
        {
            Matches(what, err, e.Message, string.Empty);
            return;
        }

        Tests.Ok(err == "-", what + ": expected error " + err + ", got a value");
    }

    private static void Matches(string what, string err, string kind, string field)
    {
        if (err == "-")
        {
            Tests.Ok(false, what + ": unexpected error " + kind + " " + field);
            return;
        }

        string[] p = err.Split(':');
        Tests.Ok(Norm(p[0]) == Norm(kind), what + ": expected " + err + ", got " + kind + " " + field);
        if (p.Length > 1 && field.Length > 0)
        {
            Tests.Ok(p[1] == field, what + ": expected field " + p[1] + ", got " + field);
        }
    }

    private static void Near(string what, double got, double want, double k, double eps, double scale)
    {
        double tol = k * eps * scale;
        Tests.Ok(Math.Abs(got - want) <= tol, what + ": got " + got + ", want " + want + ", tolerance " + tol);
    }

    private static Extrapolate Ext(Row r) => r["ext"] == "end" ? Extrapolate.EndPiece : Extrapolate.Error;

    private static int rows;

    internal static void Run(string dir)
    {
        foreach (bool f32 in new[] { false, true })
        {
            string sfx = f32 ? "_f32" : string.Empty;
            double eps = f32 ? Math.Pow(2, -23) : Math.Pow(2, -52);
            foreach (Row r in Read(Path.Combine(dir, "slopes" + sfx + ".tsv")))
            {
                string what = "slopes " + f32 + " " + r["item"] + " " + r["case"];
                rows++;
                Run1(what, r, () =>
                {
                    double[] got = Slopes(f32, r["item"], r.List("x"), r.List("y"), r.List("extra"));
                    double[] want = r.List("slopes");
                    Tests.Ok(got.Length == want.Length, what + ": length");
                    for (int i = 0; i < want.Length && i < got.Length; i++)
                    {
                        Near(what + "[" + i + "]", got[i], want[i], r.Num("k"), eps, r.Num("scale"));
                    }
                });
            }

            foreach (Row r in Read(Path.Combine(dir, "points" + sfx + ".tsv")))
            {
                string item = r["item"];
                string what = "points " + f32 + " " + item + " " + r["case"] + " t=" + r["t"];
                rows++;
                Run1(what, r, () => Point(f32, item, r, eps, what));
            }

            foreach (Row r in Read(Path.Combine(dir, "integrals" + sfx + ".tsv")))
            {
                string item = r["item"];
                string what = "integrals " + f32 + " " + item + " " + r["case"] + " " + r["a"] + ".." + r["b"];
                rows++;
                Run1(what, r, () => Integral(f32, item, r, eps, what));
            }

            foreach (Row r in Read(Path.Combine(dir, "grid2d" + sfx + ".tsv")))
            {
                string what = "grid2d " + f32 + " " + r["item"] + " " + r["case"] + " " + r["px"] + "," + r["py"];
                rows++;
                Run1(what, r, () => Grid(f32, r, eps, what));
            }
        }

        Tests.Ok(rows > 4000, "rows replayed: " + rows);
        Console.WriteLine("replayed " + rows + " rows");
    }

    private static void Point(bool f32, string item, Row r, double eps, string what)
    {
        double[] x = r.List("x"), y = r.List("y");
        double t = r.Num("t");
        double value, d1, d2 = double.NaN;
        if (item == "linear")
        {
            Eval2 e = f32 ? Interp.LinearEval(F(x), F(y), Ext(r), (float)t) : Interp.LinearEval(x, y, Ext(r), t);
            (value, d1) = (e.Value, e.Derivative);
        }
        else
        {
            double[] d = Slopes(f32, item, x, y, r.List("extra"));
            Eval3 e = f32 ? Interp.CubicEval(F(x), F(y), F(d), Ext(r), (float)t) : Interp.CubicEval(x, y, d, Ext(r), t);
            (value, d1, d2) = (e.Value, e.Derivative, e.SecondDerivative);
        }

        double k = r.Num("k");
        Near(what + " value", value, r.Num("value"), k, eps, r.Num("s0"));
        Near(what + " d1", d1, r.Num("d1"), k, eps, r.Num("s1"));
        if (r.Has("d2"))
        {
            Near(what + " d2", d2, r.Num("d2"), k, eps, r.Num("s2"));
        }
    }

    private static void Integral(bool f32, string item, Row r, double eps, string what)
    {
        double[] x = r.List("x"), y = r.List("y");
        double a = r.Num("a"), b = r.Num("b");
        double got;
        if (item == "linear")
        {
            got = f32 ? Interp.LinearIntegral(F(x), F(y), Ext(r), (float)a, (float)b) : Interp.LinearIntegral(x, y, Ext(r), a, b);
        }
        else
        {
            double[] d = Slopes(f32, item, x, y, r.List("extra"));
            got = f32 ? Interp.CubicIntegral(F(x), F(y), F(d), Ext(r), (float)a, (float)b) : Interp.CubicIntegral(x, y, d, Ext(r), a, b);
        }

        Near(what, got, r.Num("integral"), r.Num("k"), eps, r.Num("scale"));
    }

    private static void Grid(bool f32, Row r, double eps, string what)
    {
        double[] x = r.List("x"), y = r.List("y"), z = r.List("z");
        double px = r.Num("px"), py = r.Num("py");
        Surface s;
        if (r["item"] == "bilinear")
        {
            s = f32 ? Interp.Bilinear(F(x), F(y), F(z), (float)px, (float)py, Ext(r)) : Interp.Bilinear(x, y, z, px, py, Ext(r));
        }
        else if (f32)
        {
            float[] sl = Interp.BicubicSlopes(F(x), F(y), F(z));
            s = Interp.Bicubic(F(x), F(y), F(z), sl, (float)px, (float)py, Ext(r));
        }
        else
        {
            double[] sl = Interp.BicubicSlopes(x, y, z);
            s = Interp.Bicubic(x, y, z, sl, px, py, Ext(r));
        }

        double k = r.Num("k");
        Near(what + " value", s.Value, r.Num("value"), k, eps, r.Num("s0"));
        Near(what + " dx", s.Dx, r.Num("dx"), k, eps, r.Num("sx"));
        Near(what + " dy", s.Dy, r.Num("dy"), k, eps, r.Num("sy"));
    }
}
