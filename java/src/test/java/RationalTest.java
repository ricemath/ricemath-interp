import com.ricemath.interp.ErrorKind;
import com.ricemath.interp.Extrapolate;
import com.ricemath.interp.Interp;
import com.ricemath.interp.InterpException;

/**
 * The Floater-Hormann functions through the Java binding: the exact cubic of the Rust tests (value 1e-11,
 * derivative 1e-9), the float form, and invalid inputs. Usage: RationalTest.
 */
public final class RationalTest {
    private static final double[] X = {0.0, 0.3, 0.5, 1.1, 1.4, 2.0, 2.7};

    private RationalTest() {
    }

    static double p(double t) {
        return 1.0 - 2.0 * t + 0.5 * t * t - t * t * t;
    }

    static double dp(double t) {
        return -2.0 + t - 3.0 * t * t;
    }

    static void check(boolean ok, String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
    }

    /**
     * Run the checks.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        double[] y = new double[X.length];
        float[] xf = new float[X.length];
        float[] yf = new float[X.length];
        for (int i = 0; i < X.length; i++) {
            y[i] = p(X[i]);
            xf[i] = (float) X[i];
            yf[i] = (float) y[i];
        }
        double[] w = Interp.floaterHormannWeights(X, 3);
        for (double t : new double[] {0.1, 0.77, 1.25, 1.9, 2.4}) {
            check(Math.abs(Interp.barycentricRationalEval(X, y, w, t, Extrapolate.ERROR) - p(t)) < 1e-11, "eval");
            check(Math.abs(Interp.barycentricRationalDerivative(X, y, w, t, Extrapolate.ERROR) - dp(t)) < 1e-9,
                    "derivative");
            check(Math.abs(Interp.floaterHormann(X, y, 3, t, Extrapolate.ERROR) - p(t)) < 1e-11, "one call");
        }
        float[] wf = Interp.floaterHormannWeights(xf, 3);
        check(Math.abs(Interp.barycentricRationalEval(xf, yf, wf, 1.25f, Extrapolate.ERROR) - p(1.25)) < 1e-3, "f32");
        check(Math.abs(Interp.floaterHormann(xf, yf, 3, 1.25f, Extrapolate.ERROR) - p(1.25)) < 1e-3, "f32 one call");
        check(Math.abs(Interp.barycentricRationalDerivative(xf, yf, wf, 1.25f, Extrapolate.ERROR) - dp(1.25)) < 1e-2,
                "f32 derivative");
        check(Math.abs(Interp.floaterHormann(X, y, 3, 9.0, Extrapolate.END_PIECE) - p(9.0)) < 1e-6, "end piece");
        try {
            Interp.floaterHormann(X, y, 3, 9.0, Extrapolate.ERROR);
            check(false, "no exception outside the grid");
        } catch (InterpException e) {
            check(e.kind() == ErrorKind.OUTSIDE_GRID, "kind " + e.kind());
        }
        try {
            Interp.floaterHormannWeights(X, 7);
            check(false, "no exception for d = n");
        } catch (InterpException e) {
            check(e.kind() != null, "kind");
        }
        try {
            Interp.barycentricRationalEval(X, y, new double[2], 1.0, Extrapolate.ERROR);
            check(false, "no exception for a short w");
        } catch (InterpException e) {
            check(e.kind() == ErrorKind.LENGTH_MISMATCH, "kind " + e.kind());
        }
        System.out.println("RationalTest ok");
    }
}
