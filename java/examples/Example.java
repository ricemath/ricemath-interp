import com.ricemath.interp.ErrorKind;
import com.ricemath.interp.Eval3;
import com.ricemath.interp.Extrapolate;
import com.ricemath.interp.Interp;
import com.ricemath.interp.InterpException;

public final class Example {
    private Example() {
    }

    public static void main(String[] args) {
        double[] x = {0, 1, 2, 3};
        double[] y = {0, 1, 4, 9};
        double[] d = Interp.pchipSlopes(x, y);
        Eval3 e = Interp.cubicEval(x, y, d, Extrapolate.ERROR, 1.5);
        System.out.printf("value at 1.5: %.4f%n", e.value());
        System.out.printf("area from 0 to 3: %.4f%n", Interp.cubicIntegral(x, y, d, Extrapolate.ERROR, 0, 3));
        try {
            Interp.cubicEval(x, y, d, Extrapolate.ERROR, 5);
        } catch (InterpException ex) {
            System.out.println("kind: " + ex.kind());
            System.out.println("is outside grid: " + (ex.kind() == ErrorKind.OUTSIDE_GRID));
        }
    }
}
