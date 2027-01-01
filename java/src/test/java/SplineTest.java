import com.ricemath.interp.ErrorKind;
import com.ricemath.interp.Extrapolate;
import com.ricemath.interp.Interp;
import com.ricemath.interp.Knots;
import com.ricemath.interp.Smoothing;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

/**
 * Replay of tests/bspline_data and tests/smoothing_data through the Java binding, and one invalid input
 * for each group. Usage: SplineTest DIRECTORY (the tests/ directory).
 */
public final class SplineTest {
    private static final double EPS = 2.220446049250313e-16;

    private SplineTest() {
    }

    static double[] list(String s) {
        return s.isEmpty() ? new double[0] : Arrays.stream(s.split(";")).mapToDouble(Double::parseDouble).toArray();
    }

    static List<String[]> rows(Path file, String kind) throws IOException {
        List<String[]> r = new ArrayList<>();
        for (String line : Files.readAllLines(file)) {
            if (!line.startsWith("#") && !line.isBlank()) {
                String[] c = line.split("\t", -1);
                if (c[0].equals(kind)) {
                    r.add(c);
                }
            }
        }
        return r;
    }

    static boolean near(double got, double want, double scale, double kEps) {
        return Math.abs(got - want) <= kEps * EPS * Math.max(scale, 1.0);
    }

    static double maxAbs(double[] a) {
        return Arrays.stream(a).map(Math::abs).max().orElse(0);
    }

    /**
     * Run the replay.
     *
     * @param args the tests directory
     * @throws IOException when a file cannot be read
     */
    public static void main(String[] args) throws IOException {
        Path dir = Path.of(args[0]);
        LengthTest.replay(dir.resolve("data/plain_api.tsv"));
        Path bs = dir.resolve("bspline_data").resolve("bspline.tsv");
        Path sm = dir.resolve("smoothing_data").resolve("smoothing.tsv");
        for (String[] r : rows(bs, "value")) {
            int k = Integer.parseInt(r[1]);
            double[] t = list(r[2]);
            double[] c = list(r[3]);
            int order = Integer.parseInt(r[5]);
            double scale = maxAbs(c) * Math.pow(16, order);
            double got = Interp.bsplineDerivative(t, c, k, Double.parseDouble(r[4]), order, Extrapolate.ERROR);
            Check.ok(near(got, Double.parseDouble(r[6]), scale, 256), "bspline value row");
        }
        for (String[] r : rows(bs, "integral")) {
            int k = Integer.parseInt(r[1]);
            double[] t = list(r[2]);
            double[] c = list(r[3]);
            double[] ab = list(r[4]);
            Check.ok(near(Interp.bsplineIntegral(t, c, k, ab[0], ab[1]), Double.parseDouble(r[6]), maxAbs(c), 256),
                    "bspline integral row");
        }
        for (String[] r : rows(sm, "lam")) {
            double[] x = list(r[2]);
            double[] y = list(r[3]);
            double[] w = list(r[4]);
            Smoothing f = Interp.smoothingSplineLambda(x, y, w.length == 0 ? null : w, Double.parseDouble(r[5]));
            double[] want = list(r[6]);
            for (int i = 0; i < want.length; i++) {
                Check.ok(near(f.fit()[i], want[i], maxAbs(y), 4096), "smoothing fit row");
            }
            Check.ok(near(f.edf(), Double.parseDouble(r[7]), x.length, 4096), "smoothing edf row");
        }
        double[] px = {0, 1, 2, 3, 4};
        double[] py = {1, 3, 2, 5, 4};
        Knots kn = Interp.bsplineInterpolate(px, py, 3);
        for (int i = 0; i < px.length; i++) {
            Check.ok(Math.abs(Interp.bsplineValue(kn.t(), kn.c(), 3, px[i]) - py[i]) < 1e-12, "passes through the points");
        }
        Check.ok(Interp.bsplineValue(new double[] {0, 0, 1, 1}, new double[] {0, 1}, 1, 0.25) == 0.25, "page example");
        Check.ok(Interp.bsplineValue(new float[] {0, 0, 1, 1}, new float[] {0, 1}, 1, 0.25f) == 0.25, "page example f32");
        Check.ok(Interp.bsplineBasis(new double[] {0, 0, 1, 1}, 1, 0.25).span() == 1, "span");
        Check.ok(Interp.smoothingSplineGcv(new float[] {0, 1, 2, 3, 4}, new float[] {1, 3, 2, 5, 4}, null).fit().length == 5,
                "gcv f32");
        Check.expect(ErrorKind.OUTSIDE_GRID, "x outside the knots", () ->
                Interp.bsplineValue(new double[] {0, 0, 1, 1}, new double[] {0, 1}, 1, 5.0));
        Check.expect(ErrorKind.INVALID_INPUT, "negative lambda", () -> Interp.smoothingSplineLambda(px, py, null, -1.0));
        Check.expect(ErrorKind.INVALID_INPUT, "degree above 7", () ->
                Interp.bsplineValue(new double[] {0, 0, 1, 1}, new double[] {0, 1}, 9, 0.5));
        Check.finish("SplineTest");
    }
}
