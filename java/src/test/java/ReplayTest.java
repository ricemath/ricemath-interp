import com.ricemath.interp.End;
import com.ricemath.interp.ErrorKind;
import com.ricemath.interp.Eval2;
import com.ricemath.interp.Eval3;
import com.ricemath.interp.Extrapolate;
import com.ricemath.interp.Interp;
import com.ricemath.interp.InterpException;
import com.ricemath.interp.Surface;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/**
 * Replay of the test files of the repository (tests/fixtures, f64 and f32) through the Java binding.
 * Usage: ReplayTest DIRECTORY. Scenario: each result agrees with the file at its tolerance.
 */
public final class ReplayTest {
    private ReplayTest() {
    }

    record Row(Map<String, String> cells) {
        String get(String c) {
            return cells.get(c);
        }

        double num(String c) {
            return parse(cells.get(c));
        }

        double[] list(String c) {
            String s = cells.get(c);
            if (s.equals("-")) {
                return null;
            }
            return Arrays.stream(s.split(",")).mapToDouble(ReplayTest::parse).toArray();
        }

        boolean has(String c) {
            return !cells.get(c).equals("-");
        }
    }

    static double parse(String s) {
        return switch (s.toLowerCase()) {
            case "nan" -> Double.NaN;
            case "inf", "+inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(s);
        };
    }

    static List<Row> read(Path file) throws IOException {
        List<Row> rows = new ArrayList<>();
        String[] header = null;
        for (String line : Files.readAllLines(file)) {
            if (line.startsWith("#") || line.isBlank()) {
                continue;
            }
            String[] cells = line.split("\t", -1);
            if (header == null) {
                header = cells;
                continue;
            }
            Map<String, String> m = new HashMap<>();
            for (int i = 0; i < header.length; i++) {
                m.put(header[i], cells[i]);
            }
            rows.add(new Row(m));
        }
        return rows;
    }

    static float[] f(double[] a) {
        float[] r = new float[a.length];
        for (int i = 0; i < a.length; i++) {
            r[i] = (float) a[i];
        }
        return r;
    }

    static double[] d(float[] a) {
        double[] r = new double[a.length];
        for (int i = 0; i < a.length; i++) {
            r[i] = a[i];
        }
        return r;
    }

    static End end(String item, double[] extra) {
        return switch (item) {
            case "spline_natural" -> End.natural();
            case "spline_clamped" -> End.clamped(extra[0], extra[1]);
            case "spline_second" -> End.secondDerivative(extra[0], extra[1]);
            default -> End.notAKnot();
        };
    }

    /** Slopes of one item; hermite gives its own slopes. */
    static double[] slopes(boolean f32, String item, double[] x, double[] y, double[] extra) {
        if (item.equals("hermite")) {
            if (extra.length != x.length) {
                throw new InterpException0(ErrorKind.LENGTH_MISMATCH);
            }
            return extra;
        }
        if (f32) {
            float[] fx = f(x);
            float[] fy = f(y);
            return d(switch (item) {
                case "spline_periodic" -> Interp.periodicSplineSlopes(fx, fy);
                case "pchip" -> Interp.pchipSlopes(fx, fy);
                case "akima" -> Interp.akimaSlopes(fx, fy);
                case "makima" -> Interp.makimaSlopes(fx, fy);
                default -> Interp.cubicSplineSlopes(fx, fy, end(item, extra));
            });
        }
        return switch (item) {
            case "spline_periodic" -> Interp.periodicSplineSlopes(x, y);
            case "pchip" -> Interp.pchipSlopes(x, y);
            case "akima" -> Interp.akimaSlopes(x, y);
            case "makima" -> Interp.makimaSlopes(x, y);
            default -> Interp.cubicSplineSlopes(x, y, end(item, extra));
        };
    }

    /** Stands for a length error of the fixture row of hermite slopes of the wrong length. */
    static final class InterpException0 extends RuntimeException {
        private static final long serialVersionUID = 1L;
        final ErrorKind kind;

        InterpException0(ErrorKind kind) {
            this.kind = kind;
        }
    }

    static String norm(String s) {
        return s.replace("_", "").toLowerCase();
    }

    /** Run one row; an expected error must match the kind and, when the file names it, the field. */
    static boolean run(String what, Row r, Runnable body) {
        String err = r.get("error");
        try {
            body.run();
        } catch (NumberFormatException e) {
            Check.fail(what + ": unreadable row (" + err + "): " + e.getMessage());
            return false;
        } catch (InterpException e) {
            return matches(what, err, e.kind(), e.field());
        } catch (InterpException0 e) {
            return matches(what, err, e.kind, "");
        }
        if (!err.equals("-")) {
            Check.fail(what + ": expected error " + err + ", got a value");
            return false;
        }
        return true;
    }

    static boolean matches(String what, String err, ErrorKind kind, String field) {
        if (err.equals("-")) {
            Check.fail(what + ": unexpected error " + kind + " " + field);
            return false;
        }
        String[] p = err.split(":");
        Check.ok(norm(p[0]).equals(norm(kind.name())), what + ": expected " + err + ", got " + kind + " " + field);
        if (p.length > 1 && !field.isEmpty()) {
            Check.ok(p[1].equals(field), what + ": expected field " + p[1] + ", got " + field);
        }
        return false;
    }

    static void near(String what, double got, double want, double k, double eps, double scale) {
        double tol = k * eps * scale;
        Check.ok(Math.abs(got - want) <= tol, what + ": got " + got + ", want " + want + ", tolerance " + tol);
    }

    static Extrapolate ext(Row r) {
        return r.get("ext").equals("end") ? Extrapolate.END_PIECE : Extrapolate.ERROR;
    }

    static int rows;

    static void slopeRows(Path dir, boolean f32) throws IOException {
        double eps = f32 ? 0x1p-23 : 0x1p-52;
        for (Row r : read(dir.resolve(f32 ? "slopes_f32.tsv" : "slopes.tsv"))) {
            String what = "slopes " + f32 + " " + r.get("item") + " " + r.get("case");
            rows++;
            run(what, r, () -> {
                double[] got = slopes(f32, r.get("item"), r.list("x"), r.list("y"), r.list("extra"));
                double[] want = r.list("slopes");
                Check.ok(got.length == want.length, what + ": length");
                for (int i = 0; i < want.length; i++) {
                    near(what + "[" + i + "]", got[i], want[i], r.num("k"), eps, r.num("scale"));
                }
            });
        }
    }

    static void pointRows(Path dir, boolean f32) throws IOException {
        double eps = f32 ? 0x1p-23 : 0x1p-52;
        for (Row r : read(dir.resolve(f32 ? "points_f32.tsv" : "points.tsv"))) {
            String item = r.get("item");
            String what = "points " + f32 + " " + item + " " + r.get("case") + " t=" + r.get("t");
            rows++;
            run(what, r, () -> {
                double[] x = r.list("x");
                double[] y = r.list("y");
                double t = r.num("t");
                double value;
                double d1;
                double d2 = Double.NaN;
                if (item.equals("linear")) {
                    Eval2 e = f32 ? Interp.linearEval(f(x), f(y), ext(r), (float) t) : Interp.linearEval(x, y, ext(r), t);
                    value = e.value();
                    d1 = e.derivative();
                } else {
                    double[] d = slopes(f32, item, x, y, r.list("extra"));
                    Eval3 e = f32 ? Interp.cubicEval(f(x), f(y), f(d), ext(r), (float) t)
                            : Interp.cubicEval(x, y, d, ext(r), t);
                    value = e.value();
                    d1 = e.derivative();
                    d2 = e.secondDerivative();
                }
                double k = r.num("k");
                near(what + " value", value, r.num("value"), k, eps, r.num("s0"));
                near(what + " d1", d1, r.num("d1"), k, eps, r.num("s1"));
                if (r.has("d2")) {
                    near(what + " d2", d2, r.num("d2"), k, eps, r.num("s2"));
                }
            });
        }
    }

    static void integralRows(Path dir, boolean f32) throws IOException {
        double eps = f32 ? 0x1p-23 : 0x1p-52;
        for (Row r : read(dir.resolve(f32 ? "integrals_f32.tsv" : "integrals.tsv"))) {
            String item = r.get("item");
            String what = "integrals " + f32 + " " + item + " " + r.get("case") + " " + r.get("a") + ".." + r.get("b");
            rows++;
            run(what, r, () -> {
                double[] x = r.list("x");
                double[] y = r.list("y");
                double a = r.num("a");
                double b = r.num("b");
                double got;
                if (item.equals("linear")) {
                    got = f32 ? Interp.linearIntegral(f(x), f(y), ext(r), (float) a, (float) b)
                            : Interp.linearIntegral(x, y, ext(r), a, b);
                } else {
                    double[] d = slopes(f32, item, x, y, r.list("extra"));
                    got = f32 ? Interp.cubicIntegral(f(x), f(y), f(d), ext(r), (float) a, (float) b)
                            : Interp.cubicIntegral(x, y, d, ext(r), a, b);
                }
                near(what, got, r.num("integral"), r.num("k"), eps, r.num("scale"));
            });
        }
    }

    static void gridRows(Path dir, boolean f32) throws IOException {
        double eps = f32 ? 0x1p-23 : 0x1p-52;
        for (Row r : read(dir.resolve(f32 ? "grid2d_f32.tsv" : "grid2d.tsv"))) {
            String what = "grid2d " + f32 + " " + r.get("item") + " " + r.get("case") + " " + r.get("px") + "," + r.get("py");
            rows++;
            run(what, r, () -> {
                double[] x = r.list("x");
                double[] y = r.list("y");
                double[] z = r.list("z");
                double px = r.num("px");
                double py = r.num("py");
                Surface s;
                if (r.get("item").equals("bilinear")) {
                    s = f32 ? Interp.bilinear(f(x), f(y), f(z), (float) px, (float) py, ext(r))
                            : Interp.bilinear(x, y, z, px, py, ext(r));
                } else if (f32) {
                    float[] sl = Interp.bicubicSlopes(f(x), f(y), f(z));
                    s = Interp.bicubic(f(x), f(y), f(z), sl, (float) px, (float) py, ext(r));
                } else {
                    double[] sl = Interp.bicubicSlopes(x, y, z);
                    s = Interp.bicubic(x, y, z, sl, px, py, ext(r));
                }
                double k = r.num("k");
                near(what + " value", s.value(), r.num("value"), k, eps, r.num("s0"));
                near(what + " dx", s.dx(), r.num("dx"), k, eps, r.num("sx"));
                near(what + " dy", s.dy(), r.num("dy"), k, eps, r.num("sy"));
            });
        }
    }

    /**
     * Run the replay.
     *
     * @param args the directory of the test files
     * @throws IOException when a file cannot be read
     */
    public static void main(String[] args) throws IOException {
        Path dir = Path.of(args[0]);
        for (boolean f32 : new boolean[] {false, true}) {
            slopeRows(dir, f32);
            pointRows(dir, f32);
            integralRows(dir, f32);
            gridRows(dir, f32);
        }
        Check.ok(rows > 4000, "rows replayed: " + rows);
        System.out.println("replayed " + rows + " rows");
        Check.finish("ReplayTest");
    }
}
