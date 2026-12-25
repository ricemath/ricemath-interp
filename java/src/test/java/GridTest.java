import com.ricemath.interp.ErrorKind;
import com.ricemath.interp.Gradient;
import com.ricemath.interp.Interp;
import com.ricemath.interp.InterpException;
import com.ricemath.interp.Outside;
import com.ricemath.interp.RbfFit;
import com.ricemath.interp.RbfKernel;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

/**
 * Replay of tests/ndgrid_data and tests/scattered_data through the Java binding, and one invalid input
 * for each group. Usage: GridTest DIRECTORY (the tests/ directory).
 */
public final class GridTest {
    private GridTest() {
    }

    static double[] list(String s) {
        return Arrays.stream(s.split(";")).mapToDouble(Double::parseDouble).toArray();
    }

    static List<String[]> rows(Path file) throws IOException {
        List<String[]> r = new ArrayList<>();
        for (String line : Files.readAllLines(file)) {
            if (!line.startsWith("#") && !line.isBlank()) {
                r.add(line.split("\t", -1));
            }
        }
        return r;
    }

    static double scale(double[] z) {
        return 1.0 + Arrays.stream(z).map(Math::abs).max().orElse(0) * 16.0;
    }

    /**
     * Run the check.
     *
     * @param args the tests directory
     * @throws IOException when a file cannot be read
     */
    public static void main(String[] args) throws IOException {
        Path dir = Path.of(args[0]);
        for (String[] r : rows(dir.resolve("ndgrid_data/ndgrid.tsv"))) {
            double[][] axes = Arrays.stream(r[1].split("\\|")).map(GridTest::list).toArray(double[][]::new);
            double[] z = list(r[2]);
            double[] p = list(r[3]);
            double[] want = list(r[4]);
            double tol = 1e-13 * scale(z);
            switch (r[0]) {
                case "linear" -> {
                    Gradient g = Interp.linearNdGrad(axes, z, p, Outside.ERROR);
                    Check.ok(Math.abs(g.value() - want[0]) <= tol, "linear value");
                    for (int k = 0; k < axes.length; k++) {
                        Check.ok(Math.abs(g.gradient()[k] - want[1 + k]) <= tol * 8, "linear gradient");
                    }
                    Check.ok(Math.abs(Interp.linearNd(axes, z, p) - want[0]) <= tol, "linear value only");
                }
                case "nearest" -> Check.ok(Interp.nearestNd(axes, z, p, Outside.ERROR) == want[0], "nearest");
                case "cubic3" -> {
                    double[] s = Interp.tricubicSlopes(axes[0], axes[1], axes[2], z);
                    double[] o = Interp.tricubic(axes[0], axes[1], axes[2], z, s, p, Outside.ERROR);
                    for (int k = 0; k < 4; k++) {
                        Check.ok(Math.abs(o[k] - want[k]) <= 1e-11 * scale(z), "tricubic");
                    }
                }
                default -> Check.ok(false, "unknown row " + r[0]);
            }
        }
        RbfKernel[] kernels = {RbfKernel.THIN_PLATE, RbfKernel.CUBIC, RbfKernel.GAUSSIAN, RbfKernel.MULTIQUADRIC};
        List<String> names = List.of("thin_plate", "cubic", "gaussian", "multiquadric");
        for (String[] r : rows(dir.resolve("scattered_data/scattered.tsv"))) {
            int dim = Integer.parseInt(r[2]);
            double[] pts = Arrays.stream(r[5].split("\\|")).flatMapToDouble(s -> Arrays.stream(list(s))).toArray();
            double[] y = list(r[6]);
            double[] q = list(r[7]);
            double want = Double.parseDouble(r[8]);
            if (r[0].equals("rbf")) {
                RbfKernel k = kernels[names.indexOf(r[1])];
                double shape = Double.parseDouble(r[3]);
                RbfFit f = Interp.rbfFit(k, dim, pts, y, shape, Double.parseDouble(r[4]));
                double got = Interp.rbfValue(k, dim, pts, f.coefficients(), shape, q);
                Check.ok(Math.abs(got - want) / (1 + Math.abs(want)) < 1e-8, "rbf " + r[1]);
            } else {
                double got = Interp.idwValue(dim, pts, y, Integer.parseInt(r[4]), q);
                Check.ok(Math.abs(got - want) <= 1e-13 * (1 + Math.abs(want)), "idw");
            }
        }
        double[][] ex = {{0, 1}, {0, 2}};
        Check.ok(Interp.linearNd(ex, new double[] {0, 1, 2, 3}, new double[] {0.5, 1}) == 1.5, "page example");
        float[][] exf = {{0, 1}, {0, 2}};
        Check.ok(Interp.linearNd(exf, new float[] {0, 1, 2, 3}, new float[] {0.5f, 1}) == 1.5, "page example f32");
        Check.ok(Math.abs(Interp.idwValue(1, new float[] {0, 1, 1}, new float[] {1, 2, 3}, 2, new float[] {0.5f})
                - 2.0) < 1e-5, "idw f32");
        try {
            Interp.linearNd(ex, new double[] {0, 1, 2, 3}, new double[] {5, 1});
            Check.ok(false, "a point outside the grid must throw");
        } catch (InterpException e) {
            Check.ok(e.kind() == ErrorKind.OUTSIDE_GRID, "outside the grid: " + e.kind());
        }
        try {
            Interp.idwValue(1, new double[] {0, 1, 2}, new double[] {1, 2, 3}, 0, new double[] {0.5});
            Check.ok(false, "power 0 must throw");
        } catch (InterpException e) {
            Check.ok(e.kind() == ErrorKind.INVALID_INPUT, "power 0: " + e.kind());
        }
        Check.finish("GridTest");
    }
}
