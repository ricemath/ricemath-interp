import com.ricemath.interp.ErrorKind;
import com.ricemath.interp.Interp;
import com.ricemath.interp.InterpException;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;

/**
 * Replay of tests/aaa_data/aaa.tsv through the Java binding (double and float), and invalid inputs.
 * Usage: AaaTest DIRECTORY (the tests/ directory).
 */
public final class AaaTest {
    private AaaTest() {
    }

    static double[] list(String s) {
        return Arrays.stream(s.split(";")).mapToDouble(Double::parseDouble).toArray();
    }

    static float[] floats(double[] d) {
        float[] f = new float[d.length];
        for (int i = 0; i < d.length; i++) {
            f[i] = (float) d[i];
        }
        return f;
    }

    /**
     * Run the checks.
     *
     * @param args the tests directory
     * @throws IOException when the data file cannot be read
     */
    public static void main(String[] args) throws IOException {
        int cases = 0;
        for (String line : Files.readAllLines(Path.of(args[0], "aaa_data", "aaa.tsv"))) {
            if (line.startsWith("#") || line.isBlank()) {
                continue;
            }
            String[] c = line.split("\t", -1);
            double[] z = list(c[3]);
            double[] f = list(c[4]);
            double[] q = list(c[5]);
            double[] e = list(c[6]);
            double[] fit = Interp.aaaFit(z, f, Double.parseDouble(c[1]), Integer.parseInt(c[2]));
            Check.ok(fit.length % 3 == 0 && fit.length > 0, c[0] + ": fit length " + fit.length);
            double tol = c[0].equals("rational33") ? 1e-12 : 1e-8;
            for (int i = 0; i < q.length; i++) {
                double err = Math.abs(Interp.aaaEval(fit, q[i]) - e[i]) / Math.max(Math.abs(e[i]), 1.0);
                Check.ok(err < tol, c[0] + ": error " + err);
            }
            if (c[0].equals("rational33")) {
                Check.ok(fit.length == 12, "rational33 needs 4 support points");
                float[] ff = Interp.aaaFit(floats(z), floats(f), 1e-5, Integer.parseInt(c[2]));
                double err = Math.abs(Interp.aaaEval(ff, q[0]) - e[0]) / Math.max(Math.abs(e[0]), 1.0);
                Check.ok(err < 1e-2, "float error " + err);
            }
            cases++;
        }
        Check.ok(cases > 0, "no cases");
        double[] f = {1, 2, 3, 4};
        try {
            Interp.aaaFit(new double[] {0, 1, 1, 2}, f, 1e-8, 4);
            Check.ok(false, "repeated point");
        } catch (InterpException ex) {
            Check.ok(ex.kind() != null, "kind of the repeated point");
        }
        try {
            Interp.aaaFit(new double[] {0, 1, 2, 3}, new double[] {1, 2, 3}, 1e-8, 4);
            Check.ok(false, "length mismatch");
        } catch (InterpException ex) {
            Check.ok(ex.kind() == ErrorKind.LENGTH_MISMATCH, "length mismatch: " + ex.kind());
        }
        System.out.println("AaaTest ok: " + cases + " cases");
    }
}
