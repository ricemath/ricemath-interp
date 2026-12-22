package com.ricemath.interp;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.reflect.Array;

/**
 * Interpolation: the functions of the C library as static methods.
 * Each function has a form for {@code double} and a form for {@code float}.
 * A call that the library rejects throws {@link InterpException}.
 * The methods keep no state and may run on several threads at once.
 * A call with {@code float} arrays gives {@code float} arrays; a scalar result is a {@code double}
 * (or a record of {@code double}) that holds the {@code float} result exactly.
 */
public final class Interp {
    private Interp() {
    }

    // ---- version and error names ----

    /**
     * Gives a value.
     *
     * @return the version text of the C library
     */
    public static String version() {
        return Native.callString("rm_interp_version");
    }

    /**
     * Name the kind of an error code of the C library.
     *
     * @param code an error code from the C library
     * @return the kind
     */
    public static ErrorKind errorKind(int code) {
        return ErrorKind.fromC(Native.callInt("rm_interp_error_kind", code));
    }

    /**
     * Name the kind of an error code in words.
     *
     * @param code an error code from the C library
     * @return the name of the kind
     */
    public static String errorKindName(int code) {
        return Native.callString("rm_interp_error_kind_name", code);
    }

    /**
     * Name a status code in words.
     *
     * @param status a status code from the C library
     * @return the name of the status
     */
    public static String statusName(int status) {
        return Native.callString("rm_interp_status_name", status);
    }

    // ---- slopes ----

    private static Object slopes(String fn, Object x, Object y, int work, End end) {
        int n = Array.getLength(x);
        try (Call c = new Call(x instanceof float[])) {
            Call.same("y", y, n);
            MemorySegment xs = c.in(x);
            MemorySegment ys = c.in(y);
            MemorySegment d = c.out(n);
            if (end != null) {
                c.run(fn, xs, ys, (long) n, c.end(end), c.out((long) work * n), d);
            } else if (work > 0) {
                c.run(fn, xs, ys, (long) n, c.out((long) work * n), d);
            } else {
                c.run(fn, xs, ys, (long) n, d);
            }
            return c.read(d, n);
        }
    }

    /**
     * Slopes of a cubic spline.
     *
     * @param x the knots
     * @param y the values
     * @param end the end condition
     * @return the slope at each knot
     */
    public static double[] cubicSplineSlopes(double[] x, double[] y, End end) {
        return (double[]) slopes("cubic_spline_slopes", x, y, 1, end);
    }

    /**
     * Slopes of a cubic spline.
     *
     * @param x the knots
     * @param y the values
     * @param end the end condition
     * @return the slope at each knot
     */
    public static float[] cubicSplineSlopes(float[] x, float[] y, End end) {
        return (float[]) slopes("cubic_spline_slopes", x, y, 1, end);
    }

    /**
     * Slopes of a periodic cubic spline.
     *
     * @param x the knots
     * @param y the values
     * @return the slope at each knot
     */
    public static double[] periodicSplineSlopes(double[] x, double[] y) {
        return (double[]) slopes("periodic_spline_slopes", x, y, 2, null);
    }

    /**
     * Slopes of a periodic cubic spline.
     *
     * @param x the knots
     * @param y the values
     * @return the slope at each knot
     */
    public static float[] periodicSplineSlopes(float[] x, float[] y) {
        return (float[]) slopes("periodic_spline_slopes", x, y, 2, null);
    }

    /**
     * Slopes of a PCHIP curve.
     *
     * @param x the knots
     * @param y the values
     * @return the slope at each knot
     */
    public static double[] pchipSlopes(double[] x, double[] y) {
        return (double[]) slopes("pchip_slopes", x, y, 0, null);
    }

    /**
     * Slopes of a PCHIP curve.
     *
     * @param x the knots
     * @param y the values
     * @return the slope at each knot
     */
    public static float[] pchipSlopes(float[] x, float[] y) {
        return (float[]) slopes("pchip_slopes", x, y, 0, null);
    }

    /**
     * Slopes of an Akima curve.
     *
     * @param x the knots
     * @param y the values
     * @return the slope at each knot
     */
    public static double[] akimaSlopes(double[] x, double[] y) {
        return (double[]) slopes("akima_slopes", x, y, 0, null);
    }

    /**
     * Slopes of an Akima curve.
     *
     * @param x the knots
     * @param y the values
     * @return the slope at each knot
     */
    public static float[] akimaSlopes(float[] x, float[] y) {
        return (float[]) slopes("akima_slopes", x, y, 0, null);
    }

    /**
     * Slopes of a modified Akima curve.
     *
     * @param x the knots
     * @param y the values
     * @return the slope at each knot
     */
    public static double[] makimaSlopes(double[] x, double[] y) {
        return (double[]) slopes("makima_slopes", x, y, 0, null);
    }

    /**
     * Slopes of a modified Akima curve.
     *
     * @param x the knots
     * @param y the values
     * @return the slope at each knot
     */
    public static float[] makimaSlopes(float[] x, float[] y) {
        return (float[]) slopes("makima_slopes", x, y, 0, null);
    }

    // ---- checks ----

    private static void checkGridImpl(Object x, long minPoints) {
        try (Call c = new Call(x instanceof float[])) {
            c.run("check_grid", c.in(x), (long) Array.getLength(x), minPoints);
        }
    }

    /**
     * Check that a list of knots is good to use.
     *
     * @param x the knots
     * @param minPoints the least number of knots that you accept
     */
    public static void checkGrid(double[] x, long minPoints) {
        checkGridImpl(x, minPoints);
    }

    /**
     * Check that a list of knots is good to use.
     *
     * @param x the knots
     * @param minPoints the least number of knots that you accept
     */
    public static void checkGrid(float[] x, long minPoints) {
        checkGridImpl(x, minPoints);
    }

    private static void checkValuesImpl(Object v) {
        try (Call c = new Call(v instanceof float[])) {
            c.run("check_values", c.in(v), (long) Array.getLength(v));
        }
    }

    /**
     * Check that every value is a finite number.
     *
     * @param v the values
     */
    public static void checkValues(double[] v) {
        checkValuesImpl(v);
    }

    /**
     * Check that every value is a finite number.
     *
     * @param v the values
     */
    public static void checkValues(float[] v) {
        checkValuesImpl(v);
    }

    private static long findIntervalImpl(Object x, double t) {
        try (Call c = new Call(x instanceof float[])) {
            MemorySegment out = c.arenaLong();
            c.run("find_interval", c.in(x), (long) Array.getLength(x), c.scalar(t), out);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Find the piece of the grid that holds a point.
     *
     * @param x the knots
     * @param t the point
     * @return the index of the piece, counted from 0
     */
    public static long findInterval(double[] x, double t) {
        return findIntervalImpl(x, t);
    }

    /**
     * Find the piece of the grid that holds a point.
     *
     * @param x the knots
     * @param t the point
     * @return the index of the piece, counted from 0
     */
    public static long findInterval(float[] x, float t) {
        return findIntervalImpl(x, t);
    }

    // ---- curves ----

    private static Eval2 linearEvalImpl(Object x, Object y, Extrapolate ext, double t) {
        try (Call c = new Call(x instanceof float[])) {
            MemorySegment out = c.out(2);
            c.run("linear_eval", c.curve(x, y, null, ext), c.scalar(t), out);
            double[] r = c.readDoubles(out, 2);
            return new Eval2(r[0], r[1]);
        }
    }

    /**
     * Value and slope of a broken line.
     *
     * @param x the knots
     * @param y the values
     * @param ext what to do outside the knots
     * @param t the point
     * @return the value and the slope
     */
    public static Eval2 linearEval(double[] x, double[] y, Extrapolate ext, double t) {
        return linearEvalImpl(x, y, ext, t);
    }

    /**
     * Value and slope of a broken line.
     *
     * @param x the knots
     * @param y the values
     * @param ext what to do outside the knots
     * @param t the point
     * @return the value and the slope
     */
    public static Eval2 linearEval(float[] x, float[] y, Extrapolate ext, float t) {
        return linearEvalImpl(x, y, ext, t);
    }

    private static double integral(String fn, Object x, Object y, Object d, Extrapolate ext, double a, double b) {
        try (Call c = new Call(x instanceof float[])) {
            MemorySegment out = c.out(1);
            c.run(fn, c.curve(x, y, d, ext), c.scalar(a), c.scalar(b), out);
            return c.readDoubles(out, 1)[0];
        }
    }

    /**
     * Area under a broken line.
     *
     * @param x the knots
     * @param y the values
     * @param ext what to do outside the knots
     * @param a the start of the range
     * @param b the end of the range
     * @return the integral from a to b
     */
    public static double linearIntegral(double[] x, double[] y, Extrapolate ext, double a, double b) {
        return integral("linear_integral", x, y, null, ext, a, b);
    }

    /**
     * Area under a broken line.
     *
     * @param x the knots
     * @param y the values
     * @param ext what to do outside the knots
     * @param a the start of the range
     * @param b the end of the range
     * @return the integral from a to b
     */
    public static double linearIntegral(float[] x, float[] y, Extrapolate ext, float a, float b) {
        return integral("linear_integral", x, y, null, ext, a, b);
    }

    private static Eval3 cubicEvalImpl(Object x, Object y, Object d, Extrapolate ext, double t) {
        try (Call c = new Call(x instanceof float[])) {
            MemorySegment out = c.out(3);
            c.run("cubic_eval", c.curve(x, y, d, ext), c.scalar(t), out);
            double[] r = c.readDoubles(out, 3);
            return new Eval3(r[0], r[1], r[2]);
        }
    }

    /**
     * Value, slope and second derivative of a piecewise cubic curve.
     *
     * @param x the knots
     * @param y the values
     * @param d the slopes at the knots
     * @param ext what to do outside the knots
     * @param t the point
     * @return the value, the slope and the second derivative
     */
    public static Eval3 cubicEval(double[] x, double[] y, double[] d, Extrapolate ext, double t) {
        return cubicEvalImpl(x, y, d, ext, t);
    }

    /**
     * Value, slope and second derivative of a piecewise cubic curve.
     *
     * @param x the knots
     * @param y the values
     * @param d the slopes at the knots
     * @param ext what to do outside the knots
     * @param t the point
     * @return the value, the slope and the second derivative
     */
    public static Eval3 cubicEval(float[] x, float[] y, float[] d, Extrapolate ext, float t) {
        return cubicEvalImpl(x, y, d, ext, t);
    }

    /**
     * Area under a piecewise cubic curve.
     *
     * @param x the knots
     * @param y the values
     * @param d the slopes at the knots
     * @param ext what to do outside the knots
     * @param a the start of the range
     * @param b the end of the range
     * @return the integral from a to b
     */
    public static double cubicIntegral(double[] x, double[] y, double[] d, Extrapolate ext, double a, double b) {
        return integral("cubic_integral", x, y, d, ext, a, b);
    }

    /**
     * Area under a piecewise cubic curve.
     *
     * @param x the knots
     * @param y the values
     * @param d the slopes at the knots
     * @param ext what to do outside the knots
     * @param a the start of the range
     * @param b the end of the range
     * @return the integral from a to b
     */
    public static double cubicIntegral(float[] x, float[] y, float[] d, Extrapolate ext, float a, float b) {
        return integral("cubic_integral", x, y, d, ext, a, b);
    }

    // ---- batches ----

    private static Object values(String fn, Object x, Object y, Object d, Extrapolate ext, Object t) {
        int m = Array.getLength(t);
        try (Call c = new Call(x instanceof float[])) {
            MemorySegment out = c.out(m);
            c.run(fn, c.curve(x, y, d, ext), c.in(t), (long) m, out);
            return c.read(out, m);
        }
    }

    /**
     * Values of a broken line at many sorted points.
     *
     * @param x the knots
     * @param y the values
     * @param ext what to do outside the knots
     * @param t the points, sorted from small to large
     * @return the value at each point
     */
    public static double[] linearValuesSorted(double[] x, double[] y, Extrapolate ext, double[] t) {
        return (double[]) values("linear_values_sorted", x, y, null, ext, t);
    }

    /**
     * Values of a broken line at many sorted points.
     *
     * @param x the knots
     * @param y the values
     * @param ext what to do outside the knots
     * @param t the points, sorted from small to large
     * @return the value at each point
     */
    public static float[] linearValuesSorted(float[] x, float[] y, Extrapolate ext, float[] t) {
        return (float[]) values("linear_values_sorted", x, y, null, ext, t);
    }

    /**
     * Values of a piecewise cubic curve at many sorted points.
     *
     * @param x the knots
     * @param y the values
     * @param d the slopes at the knots
     * @param ext what to do outside the knots
     * @param t the points, sorted from small to large
     * @return the value at each point
     */
    public static double[] cubicValuesSorted(double[] x, double[] y, double[] d, Extrapolate ext, double[] t) {
        return (double[]) values("cubic_values_sorted", x, y, d, ext, t);
    }

    /**
     * Values of a piecewise cubic curve at many sorted points.
     *
     * @param x the knots
     * @param y the values
     * @param d the slopes at the knots
     * @param ext what to do outside the knots
     * @param t the points, sorted from small to large
     * @return the value at each point
     */
    public static float[] cubicValuesSorted(float[] x, float[] y, float[] d, Extrapolate ext, float[] t) {
        return (float[]) values("cubic_values_sorted", x, y, d, ext, t);
    }

    // ---- 2-D grids ----

    private static Surface bilinearImpl(Object x, Object y, Object z, double px, double py, Extrapolate ext) {
        try (Call c = new Call(x instanceof float[])) {
            MemorySegment out = c.out(3);
            c.run("bilinear", c.grid(x, y, z), c.scalar(px), c.scalar(py), ext.value, out);
            double[] r = c.readDoubles(out, 3);
            return new Surface(r[0], r[1], r[2]);
        }
    }

    /**
     * Height of a surface by bilinear interpolation. Element {@code z[i * y.length + j]} belongs to
     * {@code (x[i], y[j])}.
     *
     * @param x the knots in the first direction
     * @param y the knots in the second direction
     * @param z the values, {@code x.length * y.length} numbers
     * @param px the point, first direction
     * @param py the point, second direction
     * @param ext what to do outside the knots
     * @return the height and the two slopes
     */
    public static Surface bilinear(double[] x, double[] y, double[] z, double px, double py, Extrapolate ext) {
        return bilinearImpl(x, y, z, px, py, ext);
    }

    /**
     * Height of a surface by bilinear interpolation.
     *
     * @param x the knots in the first direction
     * @param y the knots in the second direction
     * @param z the values, {@code x.length * y.length} numbers
     * @param px the point, first direction
     * @param py the point, second direction
     * @param ext what to do outside the knots
     * @return the height and the two slopes
     */
    public static Surface bilinear(float[] x, float[] y, float[] z, float px, float py, Extrapolate ext) {
        return bilinearImpl(x, y, z, px, py, ext);
    }

    private static Object bicubicSlopesImpl(Object x, Object y, Object z) {
        int nx = Array.getLength(x);
        int ny = Array.getLength(y);
        try (Call c = new Call(x instanceof float[])) {
            MemorySegment g = c.grid(x, y, z);
            MemorySegment slopes = c.out(3L * nx * ny);
            c.run("bicubic_slopes", g, c.out(3L * Math.max(nx, ny)), slopes);
            return c.read(slopes, 3 * nx * ny);
        }
    }

    /**
     * Slopes for bicubic interpolation: the blocks zx, zy and zxy, each {@code x.length * y.length} numbers.
     *
     * @param x the knots in the first direction
     * @param y the knots in the second direction
     * @param z the values, {@code x.length * y.length} numbers
     * @return the slopes, three blocks
     */
    public static double[] bicubicSlopes(double[] x, double[] y, double[] z) {
        return (double[]) bicubicSlopesImpl(x, y, z);
    }

    /**
     * Slopes for bicubic interpolation: the blocks zx, zy and zxy, each {@code x.length * y.length} numbers.
     *
     * @param x the knots in the first direction
     * @param y the knots in the second direction
     * @param z the values, {@code x.length * y.length} numbers
     * @return the slopes, three blocks
     */
    public static float[] bicubicSlopes(float[] x, float[] y, float[] z) {
        return (float[]) bicubicSlopesImpl(x, y, z);
    }

    private static Surface bicubicImpl(Object x, Object y, Object z, Object slopes, double px, double py,
            Extrapolate ext) {
        try (Call c = new Call(x instanceof float[])) {
            MemorySegment g = c.grid(x, y, z);
            Call.same("slopes", slopes, 3 * Array.getLength(z));
            MemorySegment out = c.out(3);
            c.run("bicubic", g, c.in(slopes), c.scalar(px), c.scalar(py), ext.value, out);
            double[] r = c.readDoubles(out, 3);
            return new Surface(r[0], r[1], r[2]);
        }
    }

    /**
     * Height of a surface by bicubic interpolation.
     *
     * @param x the knots in the first direction
     * @param y the knots in the second direction
     * @param z the values, {@code x.length * y.length} numbers
     * @param slopes the result of {@link #bicubicSlopes(double[], double[], double[])}
     * @param px the point, first direction
     * @param py the point, second direction
     * @param ext what to do outside the knots
     * @return the height and the two slopes
     */
    public static Surface bicubic(double[] x, double[] y, double[] z, double[] slopes, double px, double py,
            Extrapolate ext) {
        return bicubicImpl(x, y, z, slopes, px, py, ext);
    }

    /**
     * Height of a surface by bicubic interpolation.
     *
     * @param x the knots in the first direction
     * @param y the knots in the second direction
     * @param z the values, {@code x.length * y.length} numbers
     * @param slopes the result of {@link #bicubicSlopes(float[], float[], float[])}
     * @param px the point, first direction
     * @param py the point, second direction
     * @param ext what to do outside the knots
     * @return the height and the two slopes
     */
    public static Surface bicubic(float[] x, float[] y, float[] z, float[] slopes, float px, float py,
            Extrapolate ext) {
        return bicubicImpl(x, y, z, slopes, px, py, ext);
    }
}
