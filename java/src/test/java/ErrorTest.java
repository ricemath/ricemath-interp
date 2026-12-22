import com.ricemath.interp.End;
import com.ricemath.interp.ErrorKind;
import com.ricemath.interp.Extrapolate;
import com.ricemath.interp.Interp;
import com.ricemath.interp.InterpException;

/** Input that the library rejects gives an exception with the kind and the fields; the process goes on. */
public final class ErrorTest {
    private ErrorTest() {
    }

    /**
     * Run the checks.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        InterpException e = Check.expect(ErrorKind.NOT_INCREASING, "equal knots",
                () -> Interp.pchipSlopes(new double[] {0, 1, 1, 2}, new double[] {1, 2, 3, 1}));
        if (e != null) {
            Check.ok(e.field().equals("x"), "field is x, got " + e.field());
            Check.ok(e.index().isPresent() && e.index().getAsLong() == 2, "index 2, got " + e.index());
            Check.ok(e.position() >= 0, "position " + e.position());
            Check.ok(e.getMessage().contains("NOT_INCREASING"), e.getMessage());
        }
        Check.expect(ErrorKind.TOO_FEW_POINTS, "one point", () -> Interp.akimaSlopes(new double[] {0}, new double[] {1}));
        Check.expect(ErrorKind.NOT_FINITE, "nan value",
                () -> Interp.checkValues(new double[] {1, Double.NaN}));
        Check.expect(ErrorKind.NOT_FINITE, "nan value f32",
                () -> Interp.checkValues(new float[] {1, Float.NaN}));
        Check.expect(ErrorKind.LENGTH_MISMATCH, "short y",
                () -> Interp.makimaSlopes(new double[] {0, 1, 2}, new double[] {1, 2}));
        Check.expect(ErrorKind.OUTSIDE_GRID, "outside", () -> Interp.linearEval(new double[] {0, 1},
                new double[] {1, 3}, Extrapolate.ERROR, 5));
        Check.expect(ErrorKind.LENGTH_MISMATCH, "short z", () -> Interp.bilinear(new double[] {0, 1},
                new double[] {0, 1}, new double[] {1, 2, 3}, 0.5, 0.5, Extrapolate.ERROR));
        Check.expect(ErrorKind.INVALID_INPUT, "nan point", () -> Interp.linearEval(new double[] {0, 1},
                new double[] {1, 3}, Extrapolate.END_PIECE, Double.NaN));
        // The process is still alive and a good call still works.
        double[] d = Interp.cubicSplineSlopes(new double[] {0, 1, 2, 3}, new double[] {0, 1, 4, 9}, End.natural());
        Check.ok(d.length == 4, "good call after errors");
        Check.ok(Interp.errorKind(3 + 256) == ErrorKind.NOT_FINITE, "errorKind decodes a code");
        Check.ok(!Interp.version().isEmpty(), "version");
        Check.finish("ErrorTest");
    }
}
