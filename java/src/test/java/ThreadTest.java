import com.ricemath.interp.End;
import com.ricemath.interp.Extrapolate;
import com.ricemath.interp.Interp;
import java.util.ArrayList;
import java.util.List;

/** Four threads call the methods at the same time and each gets the single-thread result. */
public final class ThreadTest {
    private ThreadTest() {
    }

    /**
     * Run the check.
     *
     * @param args not used
     * @throws InterruptedException when a thread is interrupted
     */
    public static void main(String[] args) throws InterruptedException {
        double[] x = new double[200];
        double[] y = new double[200];
        for (int i = 0; i < x.length; i++) {
            x[i] = i * 0.5;
            y[i] = Math.sin(i * 0.1);
        }
        double want = Interp.cubicEval(x, y, Interp.cubicSplineSlopes(x, y, End.natural()), Extrapolate.ERROR, 33.3).value();
        List<Thread> threads = new ArrayList<>();
        for (int t = 0; t < 4; t++) {
            Thread th = new Thread(() -> {
                for (int i = 0; i < 2000; i++) {
                    double[] d = Interp.cubicSplineSlopes(x, y, End.natural());
                    double got = Interp.cubicEval(x, y, d, Extrapolate.ERROR, 33.3).value();
                    if (got != want) {
                        Check.fail("thread result differs: " + got + " vs " + want);
                        return;
                    }
                }
            });
            threads.add(th);
            th.start();
        }
        for (Thread th : threads) {
            th.join();
        }
        Check.finish("ThreadTest");
    }
}
