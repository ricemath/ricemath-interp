import com.ricemath.interp.End;
import com.ricemath.interp.ErrorKind;
import com.ricemath.interp.Interp;
import com.ricemath.interp.UncertainValue;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.List;

/** Replays the reference files of the weights, with the tolerance of the Rust tests, and tests invalid input. Usage: DerivTest TESTS_DIR. */
public final class DerivTest {
    private DerivTest() {
    }

    static double[] list(String s) {
        String[] p = s.split(";");
        double[] r = new double[p.length];
        for (int i = 0; i < p.length; i++) {
            r[i] = Double.parseDouble(p[i]);
        }
        return r;
    }

    static List<String> rows(Path file) throws IOException {
        return Files.readAllLines(file).stream().filter(l -> !l.startsWith("#")).toList();
    }

    /**
     * Run the checks.
     *
     * @param args the folder tests/
     * @throws IOException when a reference file cannot be read
     */
    public static void main(String[] args) throws IOException {
        Path dir = Path.of(args[0]);
        int n = 0;
        for (String line : rows(dir.resolve("fd_weights_data/fd_weights.tsv"))) {
            String[] f = line.split("\t");
            double[] nodes = list(f[2]);
            double[] want = list(f[4]);
            double[] got = Interp.fdWeights(Double.parseDouble(f[1]), nodes, Integer.parseInt(f[3]));
            double scale = 0;
            for (double w : want) {
                scale = Math.max(scale, Math.abs(w));
            }
            for (int i = 0; i < want.length; i++) {
                Check.ok(Math.abs(got[i] - want[i]) <= 1e-12 * scale, "fd case " + n + " weight " + i);
            }
            n++;
        }
        Check.ok(n == 100, "100 fd cases, got " + n);
        n = 0;
        for (String line : rows(dir.resolve("uncertain_data/weights.tsv"))) {
            String[] f = line.split("\t");
            double[] vals = f[1].equals("-") ? new double[0] : list(f[1]);
            double[] x = list(f[2]);
            double xq = Double.parseDouble(f[3]);
            double[] want = list(f[4]);
            double[] got;
            if (f[0].equals("linear")) {
                got = Interp.influenceWeightsLinear(x, xq);
            } else {
                End end = switch (f[0]) {
                    case "not_a_knot" -> End.notAKnot();
                    case "natural" -> End.natural();
                    case "clamped" -> End.clamped(vals[0], vals[1]);
                    default -> End.secondDerivative(vals[0], vals[1]);
                };
                got = Interp.influenceWeightsCubic(x, end, xq);
            }
            for (int i = 0; i < want.length; i++) {
                Check.ok(Math.abs(got[i] - want[i]) <= 1e-12 * (1 + Math.abs(want[i])), "influence case " + n + " weight " + i);
            }
            n++;
        }
        Check.ok(n == 60, "60 influence cases, got " + n);
        UncertainValue v = Interp.linearU(new double[] {0, 1}, new double[] {10, 20}, new double[] {0.2, 0.2}, 0.5);
        Check.ok(v.value() == 15.0 && Math.abs(v.uncertainty() - 0.1414213562373095) < 1e-15, "linearU hand case");
        UncertainValue d = Interp.derivativeAtU(new float[] {0, 1, 2}, new float[] {0, 1, 4}, new float[] {0.1f, 0.1f, 0.1f}, 1f, 1, 3);
        Check.ok(Math.abs(d.value() - 2.0) < 1e-5, "float derivativeAtU");
        double[] st = Interp.fdStencilUniform(1, 2, 0);
        Check.ok(st.length == 3 && st[0] == -0.5 && st[2] == 0.5, "central stencil");
        Check.expect(ErrorKind.NOT_INCREASING, "equal x", () -> Interp.derivativeSampled(
                new double[] {0, 1, 1}, new double[] {0, 1, 2}, 1, 2));
        Check.expect(ErrorKind.INVALID_INPUT, "bad stencil kind", () -> Interp.fdStencilUniform(1, 2, 7));
        Check.finish("DerivTest");
    }
}
