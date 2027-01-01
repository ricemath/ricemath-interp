import com.ricemath.interp.Interp;
import com.ricemath.interp.RbfKernel;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.HashSet;
import java.util.Set;

/** Replay the six C size helpers from the plain API data, including zero and overflow properties. */
public final class LengthTest {
    private LengthTest() {
    }

    /**
     * Run the replay and boundary checks.
     *
     * @param file the plain API data file
     * @throws IOException when the data cannot be read
     */
    public static void replay(Path file) throws IOException {
        Set<String> wanted = Set.of("bspline_work_len", "smoothing_spline_work_len", "tricubic_slopes_len",
                "rbf_tail_len", "rbf_coef_len", "rbf_work_len");
        Set<String> seen = new HashSet<>();
        for (String line : Files.readAllLines(file)) {
            int open = line.indexOf('(');
            if (open < 0 || !wanted.contains(line.substring(0, open))) {
                continue;
            }
            String name = line.substring(0, open);
            String[] row = line.split("\t", -1);
            String arguments = row[0].substring(open + 1, row[0].lastIndexOf(')'));
            // The replay rows use Cubic; remove the enum argument before reading the counts.
            long[] a = Arrays.stream(arguments.replace("Kernel::Cubic, ", "").split(", "))
                    .mapToLong(Long::parseLong).toArray();
            long got = switch (name) {
                case "bspline_work_len" -> Interp.bsplineWorkLen(a[0], a[1]);
                case "smoothing_spline_work_len" -> Interp.smoothingSplineWorkLen(a[0]);
                case "tricubic_slopes_len" -> Interp.tricubicSlopesLen(a[0], a[1], a[2]);
                case "rbf_tail_len" -> Interp.rbfTailLen(RbfKernel.CUBIC, a[0]);
                case "rbf_coef_len" -> Interp.rbfCoefLen(RbfKernel.CUBIC, a[0], a[1]);
                case "rbf_work_len" -> Interp.rbfWorkLen(RbfKernel.CUBIC, a[0], a[1]);
                default -> throw new AssertionError(name);
            };
            Check.ok(got == Long.parseLong(row[1]), name + " replay");
            seen.add(name);
        }
        Check.ok(seen.equals(wanted), "all six size helpers replayed");
        Check.ok(Interp.bsplineWorkLen(0, 0) == 0, "empty B-spline work");
        Check.ok(Interp.smoothingSplineWorkLen(0) == 0, "empty smoothing work");
        Check.ok(Interp.tricubicSlopesLen(0, 2, 3) == 0, "empty tricubic grid");
        for (RbfKernel kernel : RbfKernel.values()) {
            long tail = Interp.rbfTailLen(kernel, 2);
            Check.ok(Interp.rbfCoefLen(kernel, 2, 0) == tail, kernel + " empty coefficients");
            Check.ok(Interp.rbfWorkLen(kernel, 2, 0) == tail * tail, kernel + " empty work");
        }
        Check.ok(Interp.rbfTailLen(RbfKernel.GAUSSIAN, 2) == 0, "Gaussian has no tail");
        Check.ok(Interp.rbfTailLen(RbfKernel.MULTIQUADRIC, 2)
                == Interp.rbfTailLen(RbfKernel.MULTIQUADRIC, 3), "constant multiquadric tail");
        Check.ok(Interp.rbfTailLen(RbfKernel.THIN_PLATE, 2)
                == Interp.rbfTailLen(RbfKernel.CUBIC, 2), "linear polynomial tails");
        Check.ok(Interp.bsplineWorkLen(Long.MAX_VALUE, 3) == -1L, "B-spline count overflow");
        Check.ok(Interp.bsplineWorkLen(1, Long.MAX_VALUE) == -1L, "B-spline degree overflow");
        Check.ok(Interp.smoothingSplineWorkLen(Long.MAX_VALUE) == -1L, "smoothing overflow");
        Check.ok(Interp.tricubicSlopesLen(Long.MAX_VALUE, 2, 3) == -1L, "tricubic overflow");
        Check.ok(Interp.rbfCoefLen(RbfKernel.CUBIC, -1L, 1) == -1L, "coefficient overflow");
        Check.ok(Interp.rbfTailLen(RbfKernel.CUBIC, -1L) == -1L, "tail overflow");
        Check.ok(Interp.rbfWorkLen(RbfKernel.GAUSSIAN, 2, Long.MAX_VALUE) == -1L, "RBF work overflow");
    }
}
