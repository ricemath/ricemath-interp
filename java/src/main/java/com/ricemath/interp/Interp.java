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

    // ---- B-splines and smoothing splines ----
    /**
     * The B-spline basis functions of degree k that are not 0 at x.
     *
     * @param t the knots
     * @param k the degree, 0 to 7
     * @param x the point
     * @return the values and the span
     */
    public static Basis bsplineBasis(double[] t, int k, double x) {
        Object[] r = SplineImpl.basis("bspline_basis", t, k, x, 0, false);
        return new Basis((double[]) r[0], (int) r[1]);
    }

    /**
     * The basis functions and their derivatives of orders 0 to order.
     *
     * @param t the knots
     * @param k the degree, 0 to 7
     * @param x the point
     * @param order the highest derivative order
     * @return the values (row r holds the derivative of order r) and the span
     */
    public static Basis bsplineBasisDerivs(double[] t, int k, double x, int order) {
        Object[] r = SplineImpl.basis("bspline_basis_derivs", t, k, x, order, true);
        return new Basis((double[]) r[0], (int) r[1]);
    }

    /**
     * The value of a B-spline at x.
     *
     * @param t the knots
     * @param c the coefficients
     * @param k the degree, 0 to 7
     * @param x the point
     * @return the value
     */
    public static double bsplineValue(double[] t, double[] c, int k, double x) {
        return SplineImpl.scalar("bspline_value", t, c, k, x, null, null, null);
    }

    /**
     * The derivative of a B-spline at x.
     *
     * @param t the knots
     * @param c the coefficients
     * @param k the degree, 0 to 7
     * @param x the point
     * @param order the derivative order
     * @param ext what to do outside the knots
     * @return the derivative
     */
    public static double bsplineDerivative(double[] t, double[] c, int k, double x, int order, Extrapolate ext) {
        return SplineImpl.scalar("bspline_derivative", t, c, k, x, (long) order, ext, null);
    }

    /**
     * The integral of a B-spline from a to b.
     *
     * @param t the knots
     * @param c the coefficients
     * @param k the degree, 0 to 7
     * @param a the start
     * @param b the end
     * @return the integral
     */
    public static double bsplineIntegral(double[] t, double[] c, int k, double a, double b) {
        return SplineImpl.scalar("bspline_integral", t, c, k, a, null, null, Double.valueOf(b));
    }

    /**
     * Insert the knot x without a change of the curve.
     *
     * @param t the knots
     * @param c the coefficients
     * @param k the degree, 0 to 7
     * @param x the new knot
     * @return the new knots and coefficients
     */
    public static Knots bsplineInsertKnot(double[] t, double[] c, int k, double x) {
        Object[] r = SplineImpl.insertKnot(t, c, k, x);
        return new Knots((double[]) r[0], (double[]) r[1]);
    }

    /**
     * The coefficients of the B-spline with the given knots that passes through the points.
     *
     * @param t the knots
     * @param x the points
     * @param y the values
     * @param k the degree, 0 to 7
     * @return the coefficients
     */
    public static double[] bsplineInterpolateKnots(double[] t, double[] x, double[] y, int k) {
        return (double[]) SplineImpl.withKnots("bspline_interpolate_knots", t, x, y, k);
    }

    /**
     * Interpolate the points with a B-spline of degree k and not-a-knot ends.
     *
     * @param x the points, increasing
     * @param y the values
     * @param k the degree, 0 to 7
     * @return the knots and coefficients
     */
    public static Knots bsplineInterpolate(double[] x, double[] y, int k) {
        return bsplineInterpolateEnd(x, y, k, BsplineEnd.NOT_A_KNOT, new double[0], new double[0]);
    }

    /**
     * Interpolate the points with a B-spline and an end condition.
     *
     * @param x the points, increasing
     * @param y the values
     * @param k the degree, 0 to 7
     * @param end the end condition
     * @param left for CLAMPED: (k-1)/2 end derivatives at the left; else empty
     * @param right for CLAMPED: (k-1)/2 end derivatives at the right; else empty
     * @return the knots and coefficients
     */
    public static Knots bsplineInterpolateEnd(double[] x, double[] y, int k, BsplineEnd end, double[] left, double[] right) {
        Object[] r = SplineImpl.interpolate(x, y, k, end, left, right);
        return new Knots((double[]) r[0], (double[]) r[1]);
    }

    /**
     * The least-squares B-spline with the given knots for the points.
     *
     * @param t the knots
     * @param x the points
     * @param y the values
     * @param k the degree, 0 to 7
     * @return the coefficients
     */
    public static double[] bsplineLeastSquares(double[] t, double[] x, double[] y, int k) {
        return (double[]) SplineImpl.withKnots("bspline_least_squares", t, x, y, k);
    }

    /**
     * A natural cubic smoothing spline with the smoothing parameter lambda.
     *
     * @param x the points, strictly increasing, at least 3
     * @param y the values
     * @param w the weights above 0, or null for unit weights
     * @param lambda the smoothing parameter, 0 or more
     * @return the fitted values, the slopes, lambda, the effective degrees of freedom and the squared error
     */
    public static Smoothing smoothingSplineLambda(double[] x, double[] y, double[] w, double lambda) {
        Object[] r = SplineImpl.smoothing("smoothing_spline_lambda", x, y, w, lambda);
        return new Smoothing((double[]) r[0], (double[]) r[1], (double) r[2], (double) r[3], (double) r[4]);
    }

    /**
     * A natural cubic smoothing spline with a given weighted squared error.
     *
     * @param x the points, strictly increasing, at least 3
     * @param y the values
     * @param w the weights above 0, or null for unit weights
     * @param target the weighted squared error to reach
     * @return the fitted values, the slopes, lambda, the effective degrees of freedom and the squared error
     */
    public static Smoothing smoothingSplineSse(double[] x, double[] y, double[] w, double target) {
        Object[] r = SplineImpl.smoothing("smoothing_spline_sse", x, y, w, target);
        return new Smoothing((double[]) r[0], (double[]) r[1], (double) r[2], (double) r[3], (double) r[4]);
    }

    /**
     * A natural cubic smoothing spline with lambda chosen by generalized cross-validation.
     *
     * @param x the points, strictly increasing, at least 3
     * @param y the values
     * @param w the weights above 0, or null for unit weights
     * @return the fitted values, the slopes, lambda, the effective degrees of freedom and the squared error
     */
    public static Smoothing smoothingSplineGcv(double[] x, double[] y, double[] w) {
        Object[] r = SplineImpl.smoothing("smoothing_spline_gcv", x, y, w, 0);
        return new Smoothing((double[]) r[0], (double[]) r[1], (double) r[2], (double) r[3], (double) r[4]);
    }

    /**
     * The B-spline basis functions of degree k that are not 0 at x.
     *
     * @param t the knots
     * @param k the degree, 0 to 7
     * @param x the point
     * @return the values and the span
     */
    public static BasisF32 bsplineBasis(float[] t, int k, float x) {
        Object[] r = SplineImpl.basis("bspline_basis", t, k, x, 0, false);
        return new BasisF32((float[]) r[0], (int) r[1]);
    }

    /**
     * The basis functions and their derivatives of orders 0 to order.
     *
     * @param t the knots
     * @param k the degree, 0 to 7
     * @param x the point
     * @param order the highest derivative order
     * @return the values (row r holds the derivative of order r) and the span
     */
    public static BasisF32 bsplineBasisDerivs(float[] t, int k, float x, int order) {
        Object[] r = SplineImpl.basis("bspline_basis_derivs", t, k, x, order, true);
        return new BasisF32((float[]) r[0], (int) r[1]);
    }

    /**
     * The value of a B-spline at x.
     *
     * @param t the knots
     * @param c the coefficients
     * @param k the degree, 0 to 7
     * @param x the point
     * @return the value
     */
    public static double bsplineValue(float[] t, float[] c, int k, float x) {
        return SplineImpl.scalar("bspline_value", t, c, k, x, null, null, null);
    }

    /**
     * The derivative of a B-spline at x.
     *
     * @param t the knots
     * @param c the coefficients
     * @param k the degree, 0 to 7
     * @param x the point
     * @param order the derivative order
     * @param ext what to do outside the knots
     * @return the derivative
     */
    public static double bsplineDerivative(float[] t, float[] c, int k, float x, int order, Extrapolate ext) {
        return SplineImpl.scalar("bspline_derivative", t, c, k, x, (long) order, ext, null);
    }

    /**
     * The integral of a B-spline from a to b.
     *
     * @param t the knots
     * @param c the coefficients
     * @param k the degree, 0 to 7
     * @param a the start
     * @param b the end
     * @return the integral
     */
    public static double bsplineIntegral(float[] t, float[] c, int k, float a, float b) {
        return SplineImpl.scalar("bspline_integral", t, c, k, a, null, null, Double.valueOf(b));
    }

    /**
     * Insert the knot x without a change of the curve.
     *
     * @param t the knots
     * @param c the coefficients
     * @param k the degree, 0 to 7
     * @param x the new knot
     * @return the new knots and coefficients
     */
    public static KnotsF32 bsplineInsertKnot(float[] t, float[] c, int k, float x) {
        Object[] r = SplineImpl.insertKnot(t, c, k, x);
        return new KnotsF32((float[]) r[0], (float[]) r[1]);
    }

    /**
     * The coefficients of the B-spline with the given knots that passes through the points.
     *
     * @param t the knots
     * @param x the points
     * @param y the values
     * @param k the degree, 0 to 7
     * @return the coefficients
     */
    public static float[] bsplineInterpolateKnots(float[] t, float[] x, float[] y, int k) {
        return (float[]) SplineImpl.withKnots("bspline_interpolate_knots", t, x, y, k);
    }

    /**
     * Interpolate the points with a B-spline of degree k and not-a-knot ends.
     *
     * @param x the points, increasing
     * @param y the values
     * @param k the degree, 0 to 7
     * @return the knots and coefficients
     */
    public static KnotsF32 bsplineInterpolate(float[] x, float[] y, int k) {
        return bsplineInterpolateEnd(x, y, k, BsplineEnd.NOT_A_KNOT, new float[0], new float[0]);
    }

    /**
     * Interpolate the points with a B-spline and an end condition.
     *
     * @param x the points, increasing
     * @param y the values
     * @param k the degree, 0 to 7
     * @param end the end condition
     * @param left for CLAMPED: (k-1)/2 end derivatives at the left; else empty
     * @param right for CLAMPED: (k-1)/2 end derivatives at the right; else empty
     * @return the knots and coefficients
     */
    public static KnotsF32 bsplineInterpolateEnd(float[] x, float[] y, int k, BsplineEnd end, float[] left, float[] right) {
        Object[] r = SplineImpl.interpolate(x, y, k, end, left, right);
        return new KnotsF32((float[]) r[0], (float[]) r[1]);
    }

    /**
     * The least-squares B-spline with the given knots for the points.
     *
     * @param t the knots
     * @param x the points
     * @param y the values
     * @param k the degree, 0 to 7
     * @return the coefficients
     */
    public static float[] bsplineLeastSquares(float[] t, float[] x, float[] y, int k) {
        return (float[]) SplineImpl.withKnots("bspline_least_squares", t, x, y, k);
    }

    /**
     * A natural cubic smoothing spline with the smoothing parameter lambda.
     *
     * @param x the points, strictly increasing, at least 3
     * @param y the values
     * @param w the weights above 0, or null for unit weights
     * @param lambda the smoothing parameter, 0 or more
     * @return the fitted values, the slopes, lambda, the effective degrees of freedom and the squared error
     */
    public static SmoothingF32 smoothingSplineLambda(float[] x, float[] y, float[] w, float lambda) {
        Object[] r = SplineImpl.smoothing("smoothing_spline_lambda", x, y, w, lambda);
        return new SmoothingF32((float[]) r[0], (float[]) r[1], (double) r[2], (double) r[3], (double) r[4]);
    }

    /**
     * A natural cubic smoothing spline with a given weighted squared error.
     *
     * @param x the points, strictly increasing, at least 3
     * @param y the values
     * @param w the weights above 0, or null for unit weights
     * @param target the weighted squared error to reach
     * @return the fitted values, the slopes, lambda, the effective degrees of freedom and the squared error
     */
    public static SmoothingF32 smoothingSplineSse(float[] x, float[] y, float[] w, float target) {
        Object[] r = SplineImpl.smoothing("smoothing_spline_sse", x, y, w, target);
        return new SmoothingF32((float[]) r[0], (float[]) r[1], (double) r[2], (double) r[3], (double) r[4]);
    }

    /**
     * A natural cubic smoothing spline with lambda chosen by generalized cross-validation.
     *
     * @param x the points, strictly increasing, at least 3
     * @param y the values
     * @param w the weights above 0, or null for unit weights
     * @return the fitted values, the slopes, lambda, the effective degrees of freedom and the squared error
     */
    public static SmoothingF32 smoothingSplineGcv(float[] x, float[] y, float[] w) {
        Object[] r = SplineImpl.smoothing("smoothing_spline_gcv", x, y, w, 0);
        return new SmoothingF32((float[]) r[0], (float[]) r[1], (double) r[2], (double) r[3], (double) r[4]);
    }

    /**
     * Weights of the derivative of order derivative_order at x0 for the nodes: out has n_nodes values.
     *
     * @param x0 a number
     * @param nodes an array of numbers
     * @param derivativeOrder a count or order
     * @return the table of numbers
     */
    public static double[] fdWeights(double x0, double[] nodes, int derivativeOrder) {
        try (Call c = new Call(false)) {
            int n = nodes.length;
            MemorySegment outSeg = c.out(n);
            MemorySegment workSeg = c.out(n);
            c.run("fd_weights", c.scalar(x0), c.in(nodes), (long) nodes.length, (long) derivativeOrder, outSeg, (long) n, workSeg, (long) n);
            return (double[]) c.read(outSeg, n);
        }
    }

    /**
     * Weights of all orders 0..=max_order: out has (max_order+1)*n_nodes values, row m for order m.
     *
     * @param x0 a number
     * @param nodes an array of numbers
     * @param maxOrder a count or order
     * @return the table of numbers
     */
    public static double[] fdWeightsAllOrders(double x0, double[] nodes, int maxOrder) {
        try (Call c = new Call(false)) {
            int n = nodes.length;
            MemorySegment outSeg = c.out((maxOrder + 1) * n);
            c.run("fd_weights_all_orders", c.scalar(x0), c.in(nodes), (long) nodes.length, (long) maxOrder, outSeg, (long) (maxOrder + 1) * n);
            return (double[]) c.read(outSeg, (maxOrder + 1) * n);
        }
    }

    /**
     * Weights of a standard stencil on spacing 1 (kind 0 central, 1 forward, 2 backward); *count gets the number of points.
     *
     * @param derivativeOrder a count or order
     * @param accuracyOrder a count or order
     * @param kind the kind: 0 central, 1 forward, 2 backward
     * @return the weights, one for each point
     */
    public static double[] fdStencilUniform(int derivativeOrder, int accuracyOrder, int kind) {
        try (Call c = new Call(false)) {
            int n = 0;
            MemorySegment outSeg = c.out(derivativeOrder + accuracyOrder + 2);
            MemorySegment cnt = c.arenaLong();
            c.run("fd_stencil_uniform", (long) derivativeOrder, (long) accuracyOrder, kind, outSeg, (long) derivativeOrder + accuracyOrder + 2, cnt);
            int m = (int) cnt.get(ValueLayout.JAVA_LONG, 0);
            return java.util.Arrays.copyOf((double[]) c.read(outSeg, derivativeOrder + accuracyOrder + 2), m);
        }
    }

    /**
     * Derivative of sampled data at every sample: out has n_x values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param derivativeOrder a count or order
     * @param points a count or order
     * @return the table of numbers
     */
    public static double[] derivativeSampled(double[] x, double[] y, int derivativeOrder, int points) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment outSeg = c.out(n);
            c.run("derivative_sampled", c.in(x), (long) x.length, c.in(y), (long) y.length, (long) derivativeOrder, (long) points, outSeg, (long) n);
            return (double[]) c.read(outSeg, n);
        }
    }

    /**
     * Derivative of sampled data at xq (inside the data); out: 1 value.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param xq a number
     * @param derivativeOrder a count or order
     * @param points a count or order
     * @return the number
     */
    public static double derivativeAt(double[] x, double[] y, double xq, int derivativeOrder, int points) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment res = c.out(1);
            c.run("derivative_at", c.in(x), (long) x.length, c.in(y), (long) y.length, c.scalar(xq), (long) derivativeOrder, (long) points, res);
            return (double) c.readDoubles(res, 1)[0];
        }
    }

    /**
     * Derivative and its uncertainty at every sample: out and out_u have n_x values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param derivativeOrder a count or order
     * @param points a count or order
     * @return the values and their uncertainties, two arrays
     */
    public static double[][] derivativeSampledU(double[] x, double[] y, double[] uY, int derivativeOrder, int points) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment outSeg = c.out(n);
            MemorySegment outUSeg = c.out(n);
            c.run("derivative_sampled_u", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, (long) derivativeOrder, (long) points, outSeg, (long) n, outUSeg, (long) n);
            return new double[][] {(double[]) c.read(outSeg, n), (double[]) c.read(outUSeg, n)};
        }
    }

    /**
     * Derivative and its uncertainty at xq; out: 2 values (value, uncertainty).
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @param derivativeOrder a count or order
     * @param points a count or order
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue derivativeAtU(double[] x, double[] y, double[] uY, double xq, int derivativeOrder, int points) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment res = c.out(2);
            c.run("derivative_at_u", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), (long) derivativeOrder, (long) points, res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Noise gain sqrt(sum w^2) of a weight table; out: 1 value.
     *
     * @param weights an array of numbers
     * @return the number
     */
    public static double noiseGain(double[] weights) {
        try (Call c = new Call(false)) {
            int n = weights.length;
            MemorySegment res = c.out(1);
            c.run("noise_gain", c.in(weights), (long) weights.length, res);
            return (double) c.readDoubles(res, 1)[0];
        }
    }

    /**
     * Weights of the table values for linear interpolation at xq: out has n_x values.
     *
     * @param x an array of numbers
     * @param xq a number
     * @return the table of numbers
     */
    public static double[] influenceWeightsLinear(double[] x, double xq) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment outSeg = c.out(n);
            c.run("influence_weights_linear", c.in(x), (long) x.length, c.scalar(xq), outSeg, (long) n);
            return (double[]) c.read(outSeg, n);
        }
    }

    /**
     * Weights of the table values for the cubic spline at xq: out has n_x values; work needs 3*n_x.
     *
     * @param x an array of numbers
     * @param end the end condition
     * @param xq a number
     * @return the table of numbers
     */
    public static double[] influenceWeightsCubic(double[] x, End end, double xq) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment outSeg = c.out(n);
            MemorySegment workSeg = c.out(3 * n);
            c.run("influence_weights_cubic", c.in(x), (long) x.length, c.end(end), c.scalar(xq), outSeg, (long) n, workSeg, (long) 3 * n);
            return (double[]) c.read(outSeg, n);
        }
    }

    /**
     * Linear interpolation with uncertainty from independent u_y; out: 2 values (value, uncertainty).
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue linearU(double[] x, double[] y, double[] uY, double xq) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment res = c.out(2);
            c.run("linear_u", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Linear interpolation with uncertainty from a covariance matrix (n_x*n_x, row-major); out: 2 values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param cov an array of numbers
     * @param xq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue linearUCov(double[] x, double[] y, double[] cov, double xq) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment res = c.out(2);
            c.run("linear_u_cov", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(cov), (long) cov.length, c.scalar(xq), res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Linear interpolation with uncertainty of the table and of xq; out: 2 values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @param uXq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue linearUXq(double[] x, double[] y, double[] uY, double xq, double uXq) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment res = c.out(2);
            c.run("linear_u_xq", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), c.scalar(uXq), res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Covariance of the linear values at xq1 and xq2; out: 1 value.
     *
     * @param x an array of numbers
     * @param uY an array of numbers
     * @param xq1 a number
     * @param xq2 a number
     * @return the number
     */
    public static double covarianceBetweenLinear(double[] x, double[] uY, double xq1, double xq2) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment res = c.out(1);
            c.run("covariance_between_linear", c.in(x), (long) x.length, c.in(uY), (long) uY.length, c.scalar(xq1), c.scalar(xq2), res);
            return (double) c.readDoubles(res, 1)[0];
        }
    }

    /**
     * Cubic spline value with uncertainty; work needs 4*n_x; out: 2 values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param end the end condition
     * @param xq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue cubicU(double[] x, double[] y, double[] uY, End end, double xq) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment workSeg = c.out(4 * n);
            MemorySegment res = c.out(2);
            c.run("cubic_u", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.end(end), c.scalar(xq), workSeg, (long) 4 * n, res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Cubic spline value with uncertainty from a covariance matrix (n_x*n_x); work needs 4*n_x; out: 2 values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param cov an array of numbers
     * @param end the end condition
     * @param xq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue cubicUCov(double[] x, double[] y, double[] cov, End end, double xq) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment workSeg = c.out(4 * n);
            MemorySegment res = c.out(2);
            c.run("cubic_u_cov", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(cov), (long) cov.length, c.end(end), c.scalar(xq), workSeg, (long) 4 * n, res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Cubic spline value with uncertainty of the table and of xq; work needs 4*n_x; out: 2 values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param end the end condition
     * @param xq a number
     * @param uXq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue cubicUXq(double[] x, double[] y, double[] uY, End end, double xq, double uXq) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment workSeg = c.out(4 * n);
            MemorySegment res = c.out(2);
            c.run("cubic_u_xq", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.end(end), c.scalar(xq), c.scalar(uXq), workSeg, (long) 4 * n, res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Covariance of the cubic spline values at xq1 and xq2; work needs 5*n_x; out: 1 value.
     *
     * @param x an array of numbers
     * @param uY an array of numbers
     * @param end the end condition
     * @param xq1 a number
     * @param xq2 a number
     * @return the number
     */
    public static double covarianceBetweenCubic(double[] x, double[] uY, End end, double xq1, double xq2) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment workSeg = c.out(5 * n);
            MemorySegment res = c.out(1);
            c.run("covariance_between_cubic", c.in(x), (long) x.length, c.in(uY), (long) uY.length, c.end(end), c.scalar(xq1), c.scalar(xq2), workSeg, (long) 5 * n, res);
            return (double) c.readDoubles(res, 1)[0];
        }
    }

    /**
     * PCHIP value with uncertainty; work needs 3*n_x; out: 2 values; *rule_switch is 1 when the slope rule switches.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue pchipU(double[] x, double[] y, double[] uY, double xq) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment workSeg = c.out(3 * n);
            MemorySegment res = c.out(2);
            MemorySegment flag = c.arenaLong();
            c.run("pchip_u", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), workSeg, (long) 3 * n, res, flag);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], flag.get(ValueLayout.JAVA_INT, 0) != 0);
        }
    }

    /**
     * PCHIP value with uncertainty of the table and of xq; out: 2 values; *rule_switch as for pchip_u.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @param uXq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue pchipUXq(double[] x, double[] y, double[] uY, double xq, double uXq) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment workSeg = c.out(3 * n);
            MemorySegment res = c.out(2);
            MemorySegment flag = c.arenaLong();
            c.run("pchip_u_xq", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), c.scalar(uXq), workSeg, (long) 3 * n, res, flag);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], flag.get(ValueLayout.JAVA_INT, 0) != 0);
        }
    }

    /**
     * Akima value with uncertainty; work needs 3*n_x; out: 2 values; *rule_switch is 1 when the slope rule switches.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue akimaU(double[] x, double[] y, double[] uY, double xq) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment workSeg = c.out(3 * n);
            MemorySegment res = c.out(2);
            MemorySegment flag = c.arenaLong();
            c.run("akima_u", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), workSeg, (long) 3 * n, res, flag);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], flag.get(ValueLayout.JAVA_INT, 0) != 0);
        }
    }

    /**
     * Akima value with uncertainty of the table and of xq; out: 2 values; *rule_switch as for akima_u.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @param uXq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue akimaUXq(double[] x, double[] y, double[] uY, double xq, double uXq) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment workSeg = c.out(3 * n);
            MemorySegment res = c.out(2);
            MemorySegment flag = c.arenaLong();
            c.run("akima_u_xq", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), c.scalar(uXq), workSeg, (long) 3 * n, res, flag);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], flag.get(ValueLayout.JAVA_INT, 0) != 0);
        }
    }

    /**
     * Weights of the derivative of order derivative_order at x0 for the nodes: out has n_nodes values.
     *
     * @param x0 a number
     * @param nodes an array of numbers
     * @param derivativeOrder a count or order
     * @return the table of numbers
     */
    public static float[] fdWeights(float x0, float[] nodes, int derivativeOrder) {
        try (Call c = new Call(true)) {
            int n = nodes.length;
            MemorySegment outSeg = c.out(n);
            MemorySegment workSeg = c.out(n);
            c.run("fd_weights", c.scalar(x0), c.in(nodes), (long) nodes.length, (long) derivativeOrder, outSeg, (long) n, workSeg, (long) n);
            return (float[]) c.read(outSeg, n);
        }
    }

    /**
     * Weights of all orders 0..=max_order: out has (max_order+1)*n_nodes values, row m for order m.
     *
     * @param x0 a number
     * @param nodes an array of numbers
     * @param maxOrder a count or order
     * @return the table of numbers
     */
    public static float[] fdWeightsAllOrders(float x0, float[] nodes, int maxOrder) {
        try (Call c = new Call(true)) {
            int n = nodes.length;
            MemorySegment outSeg = c.out((maxOrder + 1) * n);
            c.run("fd_weights_all_orders", c.scalar(x0), c.in(nodes), (long) nodes.length, (long) maxOrder, outSeg, (long) (maxOrder + 1) * n);
            return (float[]) c.read(outSeg, (maxOrder + 1) * n);
        }
    }

    /**
     * Derivative of sampled data at every sample: out has n_x values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param derivativeOrder a count or order
     * @param points a count or order
     * @return the table of numbers
     */
    public static float[] derivativeSampled(float[] x, float[] y, int derivativeOrder, int points) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment outSeg = c.out(n);
            c.run("derivative_sampled", c.in(x), (long) x.length, c.in(y), (long) y.length, (long) derivativeOrder, (long) points, outSeg, (long) n);
            return (float[]) c.read(outSeg, n);
        }
    }

    /**
     * Derivative of sampled data at xq (inside the data); out: 1 value.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param xq a number
     * @param derivativeOrder a count or order
     * @param points a count or order
     * @return the number
     */
    public static float derivativeAt(float[] x, float[] y, float xq, int derivativeOrder, int points) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment res = c.out(1);
            c.run("derivative_at", c.in(x), (long) x.length, c.in(y), (long) y.length, c.scalar(xq), (long) derivativeOrder, (long) points, res);
            return (float) c.readDoubles(res, 1)[0];
        }
    }

    /**
     * Derivative and its uncertainty at every sample: out and out_u have n_x values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param derivativeOrder a count or order
     * @param points a count or order
     * @return the values and their uncertainties, two arrays
     */
    public static float[][] derivativeSampledU(float[] x, float[] y, float[] uY, int derivativeOrder, int points) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment outSeg = c.out(n);
            MemorySegment outUSeg = c.out(n);
            c.run("derivative_sampled_u", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, (long) derivativeOrder, (long) points, outSeg, (long) n, outUSeg, (long) n);
            return new float[][] {(float[]) c.read(outSeg, n), (float[]) c.read(outUSeg, n)};
        }
    }

    /**
     * Derivative and its uncertainty at xq; out: 2 values (value, uncertainty).
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @param derivativeOrder a count or order
     * @param points a count or order
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue derivativeAtU(float[] x, float[] y, float[] uY, float xq, int derivativeOrder, int points) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment res = c.out(2);
            c.run("derivative_at_u", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), (long) derivativeOrder, (long) points, res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Noise gain sqrt(sum w^2) of a weight table; out: 1 value.
     *
     * @param weights an array of numbers
     * @return the number
     */
    public static float noiseGain(float[] weights) {
        try (Call c = new Call(true)) {
            int n = weights.length;
            MemorySegment res = c.out(1);
            c.run("noise_gain", c.in(weights), (long) weights.length, res);
            return (float) c.readDoubles(res, 1)[0];
        }
    }

    /**
     * Weights of the table values for linear interpolation at xq: out has n_x values.
     *
     * @param x an array of numbers
     * @param xq a number
     * @return the table of numbers
     */
    public static float[] influenceWeightsLinear(float[] x, float xq) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment outSeg = c.out(n);
            c.run("influence_weights_linear", c.in(x), (long) x.length, c.scalar(xq), outSeg, (long) n);
            return (float[]) c.read(outSeg, n);
        }
    }

    /**
     * Weights of the table values for the cubic spline at xq: out has n_x values; work needs 3*n_x.
     *
     * @param x an array of numbers
     * @param end the end condition
     * @param xq a number
     * @return the table of numbers
     */
    public static float[] influenceWeightsCubic(float[] x, End end, float xq) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment outSeg = c.out(n);
            MemorySegment workSeg = c.out(3 * n);
            c.run("influence_weights_cubic", c.in(x), (long) x.length, c.end(end), c.scalar(xq), outSeg, (long) n, workSeg, (long) 3 * n);
            return (float[]) c.read(outSeg, n);
        }
    }

    /**
     * Linear interpolation with uncertainty from independent u_y; out: 2 values (value, uncertainty).
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue linearU(float[] x, float[] y, float[] uY, float xq) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment res = c.out(2);
            c.run("linear_u", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Linear interpolation with uncertainty from a covariance matrix (n_x*n_x, row-major); out: 2 values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param cov an array of numbers
     * @param xq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue linearUCov(float[] x, float[] y, float[] cov, float xq) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment res = c.out(2);
            c.run("linear_u_cov", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(cov), (long) cov.length, c.scalar(xq), res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Linear interpolation with uncertainty of the table and of xq; out: 2 values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @param uXq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue linearUXq(float[] x, float[] y, float[] uY, float xq, float uXq) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment res = c.out(2);
            c.run("linear_u_xq", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), c.scalar(uXq), res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Covariance of the linear values at xq1 and xq2; out: 1 value.
     *
     * @param x an array of numbers
     * @param uY an array of numbers
     * @param xq1 a number
     * @param xq2 a number
     * @return the number
     */
    public static float covarianceBetweenLinear(float[] x, float[] uY, float xq1, float xq2) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment res = c.out(1);
            c.run("covariance_between_linear", c.in(x), (long) x.length, c.in(uY), (long) uY.length, c.scalar(xq1), c.scalar(xq2), res);
            return (float) c.readDoubles(res, 1)[0];
        }
    }

    /**
     * Cubic spline value with uncertainty; work needs 4*n_x; out: 2 values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param end the end condition
     * @param xq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue cubicU(float[] x, float[] y, float[] uY, End end, float xq) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment workSeg = c.out(4 * n);
            MemorySegment res = c.out(2);
            c.run("cubic_u", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.end(end), c.scalar(xq), workSeg, (long) 4 * n, res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Cubic spline value with uncertainty from a covariance matrix (n_x*n_x); work needs 4*n_x; out: 2 values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param cov an array of numbers
     * @param end the end condition
     * @param xq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue cubicUCov(float[] x, float[] y, float[] cov, End end, float xq) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment workSeg = c.out(4 * n);
            MemorySegment res = c.out(2);
            c.run("cubic_u_cov", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(cov), (long) cov.length, c.end(end), c.scalar(xq), workSeg, (long) 4 * n, res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Cubic spline value with uncertainty of the table and of xq; work needs 4*n_x; out: 2 values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param end the end condition
     * @param xq a number
     * @param uXq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue cubicUXq(float[] x, float[] y, float[] uY, End end, float xq, float uXq) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment workSeg = c.out(4 * n);
            MemorySegment res = c.out(2);
            c.run("cubic_u_xq", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.end(end), c.scalar(xq), c.scalar(uXq), workSeg, (long) 4 * n, res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Covariance of the cubic spline values at xq1 and xq2; work needs 5*n_x; out: 1 value.
     *
     * @param x an array of numbers
     * @param uY an array of numbers
     * @param end the end condition
     * @param xq1 a number
     * @param xq2 a number
     * @return the number
     */
    public static float covarianceBetweenCubic(float[] x, float[] uY, End end, float xq1, float xq2) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment workSeg = c.out(5 * n);
            MemorySegment res = c.out(1);
            c.run("covariance_between_cubic", c.in(x), (long) x.length, c.in(uY), (long) uY.length, c.end(end), c.scalar(xq1), c.scalar(xq2), workSeg, (long) 5 * n, res);
            return (float) c.readDoubles(res, 1)[0];
        }
    }

    /**
     * PCHIP value with uncertainty; work needs 3*n_x; out: 2 values; *rule_switch is 1 when the slope rule switches.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue pchipU(float[] x, float[] y, float[] uY, float xq) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment workSeg = c.out(3 * n);
            MemorySegment res = c.out(2);
            MemorySegment flag = c.arenaLong();
            c.run("pchip_u", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), workSeg, (long) 3 * n, res, flag);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], flag.get(ValueLayout.JAVA_INT, 0) != 0);
        }
    }

    /**
     * PCHIP value with uncertainty of the table and of xq; out: 2 values; *rule_switch as for pchip_u.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @param uXq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue pchipUXq(float[] x, float[] y, float[] uY, float xq, float uXq) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment workSeg = c.out(3 * n);
            MemorySegment res = c.out(2);
            MemorySegment flag = c.arenaLong();
            c.run("pchip_u_xq", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), c.scalar(uXq), workSeg, (long) 3 * n, res, flag);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], flag.get(ValueLayout.JAVA_INT, 0) != 0);
        }
    }

    /**
     * Akima value with uncertainty; work needs 3*n_x; out: 2 values; *rule_switch is 1 when the slope rule switches.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue akimaU(float[] x, float[] y, float[] uY, float xq) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment workSeg = c.out(3 * n);
            MemorySegment res = c.out(2);
            MemorySegment flag = c.arenaLong();
            c.run("akima_u", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), workSeg, (long) 3 * n, res, flag);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], flag.get(ValueLayout.JAVA_INT, 0) != 0);
        }
    }

    /**
     * Akima value with uncertainty of the table and of xq; out: 2 values; *rule_switch as for akima_u.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @param uXq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue akimaUXq(float[] x, float[] y, float[] uY, float xq, float uXq) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment workSeg = c.out(3 * n);
            MemorySegment res = c.out(2);
            MemorySegment flag = c.arenaLong();
            c.run("akima_u_xq", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), c.scalar(uXq), workSeg, (long) 3 * n, res, flag);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], flag.get(ValueLayout.JAVA_INT, 0) != 0);
        }
    }

    /**
     * Weights of the derivative of order derivative_order at x0 for the nodes: out has n_nodes values.
     *
     * @param x0 a number
     * @param nodes an array of numbers
     * @param derivativeOrder a count or order
     * @return the table of numbers
     */
    public static double[] fdWeights(double x0, double[] nodes, int derivativeOrder) {
        try (Call c = new Call(false)) {
            int n = nodes.length;
            MemorySegment outSeg = c.out(n);
            MemorySegment workSeg = c.out(n);
            c.run("fd_weights", c.scalar(x0), c.in(nodes), (long) nodes.length, (long) derivativeOrder, outSeg, (long) n, workSeg, (long) n);
            return (double[]) c.read(outSeg, n);
        }
    }

    /**
     * Weights of all orders 0..=max_order: out has (max_order+1)*n_nodes values, row m for order m.
     *
     * @param x0 a number
     * @param nodes an array of numbers
     * @param maxOrder a count or order
     * @return the table of numbers
     */
    public static double[] fdWeightsAllOrders(double x0, double[] nodes, int maxOrder) {
        try (Call c = new Call(false)) {
            int n = nodes.length;
            MemorySegment outSeg = c.out((maxOrder + 1) * n);
            c.run("fd_weights_all_orders", c.scalar(x0), c.in(nodes), (long) nodes.length, (long) maxOrder, outSeg, (long) (maxOrder + 1) * n);
            return (double[]) c.read(outSeg, (maxOrder + 1) * n);
        }
    }

    /**
     * Weights of a standard stencil on spacing 1 (kind 0 central, 1 forward, 2 backward); *count gets the number of points.
     *
     * @param derivativeOrder a count or order
     * @param accuracyOrder a count or order
     * @param kind the kind: 0 central, 1 forward, 2 backward
     * @return the weights, one for each point
     */
    public static double[] fdStencilUniform(int derivativeOrder, int accuracyOrder, int kind) {
        try (Call c = new Call(false)) {
            int n = 0;
            MemorySegment outSeg = c.out(derivativeOrder + accuracyOrder + 2);
            MemorySegment cnt = c.arenaLong();
            c.run("fd_stencil_uniform", (long) derivativeOrder, (long) accuracyOrder, kind, outSeg, (long) derivativeOrder + accuracyOrder + 2, cnt);
            int m = (int) cnt.get(ValueLayout.JAVA_LONG, 0);
            return java.util.Arrays.copyOf((double[]) c.read(outSeg, derivativeOrder + accuracyOrder + 2), m);
        }
    }

    /**
     * Derivative of sampled data at every sample: out has n_x values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param derivativeOrder a count or order
     * @param points a count or order
     * @return the table of numbers
     */
    public static double[] derivativeSampled(double[] x, double[] y, int derivativeOrder, int points) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment outSeg = c.out(n);
            c.run("derivative_sampled", c.in(x), (long) x.length, c.in(y), (long) y.length, (long) derivativeOrder, (long) points, outSeg, (long) n);
            return (double[]) c.read(outSeg, n);
        }
    }

    /**
     * Derivative of sampled data at xq (inside the data); out: 1 value.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param xq a number
     * @param derivativeOrder a count or order
     * @param points a count or order
     * @return the number
     */
    public static double derivativeAt(double[] x, double[] y, double xq, int derivativeOrder, int points) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment res = c.out(1);
            c.run("derivative_at", c.in(x), (long) x.length, c.in(y), (long) y.length, c.scalar(xq), (long) derivativeOrder, (long) points, res);
            return c.readDoubles(res, 1)[0];
        }
    }

    /**
     * Derivative and its uncertainty at every sample: out and out_u have n_x values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param derivativeOrder a count or order
     * @param points a count or order
     * @return the values and their uncertainties, two arrays
     */
    public static double[][] derivativeSampledU(double[] x, double[] y, double[] uY, int derivativeOrder, int points) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment outSeg = c.out(n);
            MemorySegment outUSeg = c.out(n);
            c.run("derivative_sampled_u", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, (long) derivativeOrder, (long) points, outSeg, (long) n, outUSeg, (long) n);
            return new double[][] {(double[]) c.read(outSeg, n), (double[]) c.read(outUSeg, n)};
        }
    }

    /**
     * Derivative and its uncertainty at xq; out: 2 values (value, uncertainty).
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @param derivativeOrder a count or order
     * @param points a count or order
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue derivativeAtU(double[] x, double[] y, double[] uY, double xq, int derivativeOrder, int points) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment res = c.out(2);
            c.run("derivative_at_u", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), (long) derivativeOrder, (long) points, res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Noise gain sqrt(sum w^2) of a weight table; out: 1 value.
     *
     * @param weights an array of numbers
     * @return the number
     */
    public static double noiseGain(double[] weights) {
        try (Call c = new Call(false)) {
            int n = weights.length;
            MemorySegment res = c.out(1);
            c.run("noise_gain", c.in(weights), (long) weights.length, res);
            return c.readDoubles(res, 1)[0];
        }
    }

    /**
     * Weights of the table values for linear interpolation at xq: out has n_x values.
     *
     * @param x an array of numbers
     * @param xq a number
     * @return the table of numbers
     */
    public static double[] influenceWeightsLinear(double[] x, double xq) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment outSeg = c.out(n);
            c.run("influence_weights_linear", c.in(x), (long) x.length, c.scalar(xq), outSeg, (long) n);
            return (double[]) c.read(outSeg, n);
        }
    }

    /**
     * Weights of the table values for the cubic spline at xq: out has n_x values; work needs 3*n_x.
     *
     * @param x an array of numbers
     * @param end the end condition
     * @param xq a number
     * @return the table of numbers
     */
    public static double[] influenceWeightsCubic(double[] x, End end, double xq) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment outSeg = c.out(n);
            MemorySegment workSeg = c.out(3 * n);
            c.run("influence_weights_cubic", c.in(x), (long) x.length, c.end(end), c.scalar(xq), outSeg, (long) n, workSeg, (long) 3 * n);
            return (double[]) c.read(outSeg, n);
        }
    }

    /**
     * Linear interpolation with uncertainty from independent u_y; out: 2 values (value, uncertainty).
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue linearU(double[] x, double[] y, double[] uY, double xq) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment res = c.out(2);
            c.run("linear_u", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Linear interpolation with uncertainty from a covariance matrix (n_x*n_x, row-major); out: 2 values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param cov an array of numbers
     * @param xq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue linearUCov(double[] x, double[] y, double[] cov, double xq) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment res = c.out(2);
            c.run("linear_u_cov", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(cov), (long) cov.length, c.scalar(xq), res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Linear interpolation with uncertainty of the table and of xq; out: 2 values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @param uXq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue linearUXq(double[] x, double[] y, double[] uY, double xq, double uXq) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment res = c.out(2);
            c.run("linear_u_xq", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), c.scalar(uXq), res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Covariance of the linear values at xq1 and xq2; out: 1 value.
     *
     * @param x an array of numbers
     * @param uY an array of numbers
     * @param xq1 a number
     * @param xq2 a number
     * @return the number
     */
    public static double covarianceBetweenLinear(double[] x, double[] uY, double xq1, double xq2) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment res = c.out(1);
            c.run("covariance_between_linear", c.in(x), (long) x.length, c.in(uY), (long) uY.length, c.scalar(xq1), c.scalar(xq2), res);
            return c.readDoubles(res, 1)[0];
        }
    }

    /**
     * Cubic spline value with uncertainty; work needs 4*n_x; out: 2 values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param end the end condition
     * @param xq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue cubicU(double[] x, double[] y, double[] uY, End end, double xq) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment workSeg = c.out(4 * n);
            MemorySegment res = c.out(2);
            c.run("cubic_u", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.end(end), c.scalar(xq), workSeg, (long) 4 * n, res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Cubic spline value with uncertainty from a covariance matrix (n_x*n_x); work needs 4*n_x; out: 2 values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param cov an array of numbers
     * @param end the end condition
     * @param xq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue cubicUCov(double[] x, double[] y, double[] cov, End end, double xq) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment workSeg = c.out(4 * n);
            MemorySegment res = c.out(2);
            c.run("cubic_u_cov", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(cov), (long) cov.length, c.end(end), c.scalar(xq), workSeg, (long) 4 * n, res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Cubic spline value with uncertainty of the table and of xq; work needs 4*n_x; out: 2 values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param end the end condition
     * @param xq a number
     * @param uXq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue cubicUXq(double[] x, double[] y, double[] uY, End end, double xq, double uXq) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment workSeg = c.out(4 * n);
            MemorySegment res = c.out(2);
            c.run("cubic_u_xq", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.end(end), c.scalar(xq), c.scalar(uXq), workSeg, (long) 4 * n, res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Covariance of the cubic spline values at xq1 and xq2; work needs 5*n_x; out: 1 value.
     *
     * @param x an array of numbers
     * @param uY an array of numbers
     * @param end the end condition
     * @param xq1 a number
     * @param xq2 a number
     * @return the number
     */
    public static double covarianceBetweenCubic(double[] x, double[] uY, End end, double xq1, double xq2) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment workSeg = c.out(5 * n);
            MemorySegment res = c.out(1);
            c.run("covariance_between_cubic", c.in(x), (long) x.length, c.in(uY), (long) uY.length, c.end(end), c.scalar(xq1), c.scalar(xq2), workSeg, (long) 5 * n, res);
            return c.readDoubles(res, 1)[0];
        }
    }

    /**
     * PCHIP value with uncertainty; work needs 3*n_x; out: 2 values; *rule_switch is 1 when the slope rule switches.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue pchipU(double[] x, double[] y, double[] uY, double xq) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment workSeg = c.out(3 * n);
            MemorySegment res = c.out(2);
            MemorySegment flag = c.arenaLong();
            c.run("pchip_u", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), workSeg, (long) 3 * n, res, flag);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], flag.get(ValueLayout.JAVA_INT, 0) != 0);
        }
    }

    /**
     * PCHIP value with uncertainty of the table and of xq; out: 2 values; *rule_switch as for pchip_u.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @param uXq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue pchipUXq(double[] x, double[] y, double[] uY, double xq, double uXq) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment workSeg = c.out(3 * n);
            MemorySegment res = c.out(2);
            MemorySegment flag = c.arenaLong();
            c.run("pchip_u_xq", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), c.scalar(uXq), workSeg, (long) 3 * n, res, flag);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], flag.get(ValueLayout.JAVA_INT, 0) != 0);
        }
    }

    /**
     * Akima value with uncertainty; work needs 3*n_x; out: 2 values; *rule_switch is 1 when the slope rule switches.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue akimaU(double[] x, double[] y, double[] uY, double xq) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment workSeg = c.out(3 * n);
            MemorySegment res = c.out(2);
            MemorySegment flag = c.arenaLong();
            c.run("akima_u", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), workSeg, (long) 3 * n, res, flag);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], flag.get(ValueLayout.JAVA_INT, 0) != 0);
        }
    }

    /**
     * Akima value with uncertainty of the table and of xq; out: 2 values; *rule_switch as for akima_u.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @param uXq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue akimaUXq(double[] x, double[] y, double[] uY, double xq, double uXq) {
        try (Call c = new Call(false)) {
            int n = x.length;
            MemorySegment workSeg = c.out(3 * n);
            MemorySegment res = c.out(2);
            MemorySegment flag = c.arenaLong();
            c.run("akima_u_xq", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), c.scalar(uXq), workSeg, (long) 3 * n, res, flag);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], flag.get(ValueLayout.JAVA_INT, 0) != 0);
        }
    }

    /**
     * Weights of the derivative of order derivative_order at x0 for the nodes: out has n_nodes values.
     *
     * @param x0 a number
     * @param nodes an array of numbers
     * @param derivativeOrder a count or order
     * @return the table of numbers
     */
    public static float[] fdWeights(float x0, float[] nodes, int derivativeOrder) {
        try (Call c = new Call(true)) {
            int n = nodes.length;
            MemorySegment outSeg = c.out(n);
            MemorySegment workSeg = c.out(n);
            c.run("fd_weights", c.scalar(x0), c.in(nodes), (long) nodes.length, (long) derivativeOrder, outSeg, (long) n, workSeg, (long) n);
            return (float[]) c.read(outSeg, n);
        }
    }

    /**
     * Weights of all orders 0..=max_order: out has (max_order+1)*n_nodes values, row m for order m.
     *
     * @param x0 a number
     * @param nodes an array of numbers
     * @param maxOrder a count or order
     * @return the table of numbers
     */
    public static float[] fdWeightsAllOrders(float x0, float[] nodes, int maxOrder) {
        try (Call c = new Call(true)) {
            int n = nodes.length;
            MemorySegment outSeg = c.out((maxOrder + 1) * n);
            c.run("fd_weights_all_orders", c.scalar(x0), c.in(nodes), (long) nodes.length, (long) maxOrder, outSeg, (long) (maxOrder + 1) * n);
            return (float[]) c.read(outSeg, (maxOrder + 1) * n);
        }
    }

    /**
     * Derivative of sampled data at every sample: out has n_x values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param derivativeOrder a count or order
     * @param points a count or order
     * @return the table of numbers
     */
    public static float[] derivativeSampled(float[] x, float[] y, int derivativeOrder, int points) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment outSeg = c.out(n);
            c.run("derivative_sampled", c.in(x), (long) x.length, c.in(y), (long) y.length, (long) derivativeOrder, (long) points, outSeg, (long) n);
            return (float[]) c.read(outSeg, n);
        }
    }

    /**
     * Derivative of sampled data at xq (inside the data); out: 1 value.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param xq a number
     * @param derivativeOrder a count or order
     * @param points a count or order
     * @return the number
     */
    public static float derivativeAt(float[] x, float[] y, float xq, int derivativeOrder, int points) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment res = c.out(1);
            c.run("derivative_at", c.in(x), (long) x.length, c.in(y), (long) y.length, c.scalar(xq), (long) derivativeOrder, (long) points, res);
            return (float) c.readDoubles(res, 1)[0];
        }
    }

    /**
     * Derivative and its uncertainty at every sample: out and out_u have n_x values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param derivativeOrder a count or order
     * @param points a count or order
     * @return the values and their uncertainties, two arrays
     */
    public static float[][] derivativeSampledU(float[] x, float[] y, float[] uY, int derivativeOrder, int points) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment outSeg = c.out(n);
            MemorySegment outUSeg = c.out(n);
            c.run("derivative_sampled_u", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, (long) derivativeOrder, (long) points, outSeg, (long) n, outUSeg, (long) n);
            return new float[][] {(float[]) c.read(outSeg, n), (float[]) c.read(outUSeg, n)};
        }
    }

    /**
     * Derivative and its uncertainty at xq; out: 2 values (value, uncertainty).
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @param derivativeOrder a count or order
     * @param points a count or order
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue derivativeAtU(float[] x, float[] y, float[] uY, float xq, int derivativeOrder, int points) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment res = c.out(2);
            c.run("derivative_at_u", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), (long) derivativeOrder, (long) points, res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Noise gain sqrt(sum w^2) of a weight table; out: 1 value.
     *
     * @param weights an array of numbers
     * @return the number
     */
    public static float noiseGain(float[] weights) {
        try (Call c = new Call(true)) {
            int n = weights.length;
            MemorySegment res = c.out(1);
            c.run("noise_gain", c.in(weights), (long) weights.length, res);
            return (float) c.readDoubles(res, 1)[0];
        }
    }

    /**
     * Weights of the table values for linear interpolation at xq: out has n_x values.
     *
     * @param x an array of numbers
     * @param xq a number
     * @return the table of numbers
     */
    public static float[] influenceWeightsLinear(float[] x, float xq) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment outSeg = c.out(n);
            c.run("influence_weights_linear", c.in(x), (long) x.length, c.scalar(xq), outSeg, (long) n);
            return (float[]) c.read(outSeg, n);
        }
    }

    /**
     * Weights of the table values for the cubic spline at xq: out has n_x values; work needs 3*n_x.
     *
     * @param x an array of numbers
     * @param end the end condition
     * @param xq a number
     * @return the table of numbers
     */
    public static float[] influenceWeightsCubic(float[] x, End end, float xq) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment outSeg = c.out(n);
            MemorySegment workSeg = c.out(3 * n);
            c.run("influence_weights_cubic", c.in(x), (long) x.length, c.end(end), c.scalar(xq), outSeg, (long) n, workSeg, (long) 3 * n);
            return (float[]) c.read(outSeg, n);
        }
    }

    /**
     * Linear interpolation with uncertainty from independent u_y; out: 2 values (value, uncertainty).
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue linearU(float[] x, float[] y, float[] uY, float xq) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment res = c.out(2);
            c.run("linear_u", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Linear interpolation with uncertainty from a covariance matrix (n_x*n_x, row-major); out: 2 values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param cov an array of numbers
     * @param xq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue linearUCov(float[] x, float[] y, float[] cov, float xq) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment res = c.out(2);
            c.run("linear_u_cov", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(cov), (long) cov.length, c.scalar(xq), res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Linear interpolation with uncertainty of the table and of xq; out: 2 values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @param uXq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue linearUXq(float[] x, float[] y, float[] uY, float xq, float uXq) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment res = c.out(2);
            c.run("linear_u_xq", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), c.scalar(uXq), res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Covariance of the linear values at xq1 and xq2; out: 1 value.
     *
     * @param x an array of numbers
     * @param uY an array of numbers
     * @param xq1 a number
     * @param xq2 a number
     * @return the number
     */
    public static float covarianceBetweenLinear(float[] x, float[] uY, float xq1, float xq2) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment res = c.out(1);
            c.run("covariance_between_linear", c.in(x), (long) x.length, c.in(uY), (long) uY.length, c.scalar(xq1), c.scalar(xq2), res);
            return (float) c.readDoubles(res, 1)[0];
        }
    }

    /**
     * Cubic spline value with uncertainty; work needs 4*n_x; out: 2 values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param end the end condition
     * @param xq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue cubicU(float[] x, float[] y, float[] uY, End end, float xq) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment workSeg = c.out(4 * n);
            MemorySegment res = c.out(2);
            c.run("cubic_u", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.end(end), c.scalar(xq), workSeg, (long) 4 * n, res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Cubic spline value with uncertainty from a covariance matrix (n_x*n_x); work needs 4*n_x; out: 2 values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param cov an array of numbers
     * @param end the end condition
     * @param xq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue cubicUCov(float[] x, float[] y, float[] cov, End end, float xq) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment workSeg = c.out(4 * n);
            MemorySegment res = c.out(2);
            c.run("cubic_u_cov", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(cov), (long) cov.length, c.end(end), c.scalar(xq), workSeg, (long) 4 * n, res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Cubic spline value with uncertainty of the table and of xq; work needs 4*n_x; out: 2 values.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param end the end condition
     * @param xq a number
     * @param uXq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue cubicUXq(float[] x, float[] y, float[] uY, End end, float xq, float uXq) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment workSeg = c.out(4 * n);
            MemorySegment res = c.out(2);
            c.run("cubic_u_xq", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.end(end), c.scalar(xq), c.scalar(uXq), workSeg, (long) 4 * n, res);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], false);
        }
    }

    /**
     * Covariance of the cubic spline values at xq1 and xq2; work needs 5*n_x; out: 1 value.
     *
     * @param x an array of numbers
     * @param uY an array of numbers
     * @param end the end condition
     * @param xq1 a number
     * @param xq2 a number
     * @return the number
     */
    public static float covarianceBetweenCubic(float[] x, float[] uY, End end, float xq1, float xq2) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment workSeg = c.out(5 * n);
            MemorySegment res = c.out(1);
            c.run("covariance_between_cubic", c.in(x), (long) x.length, c.in(uY), (long) uY.length, c.end(end), c.scalar(xq1), c.scalar(xq2), workSeg, (long) 5 * n, res);
            return (float) c.readDoubles(res, 1)[0];
        }
    }

    /**
     * PCHIP value with uncertainty; work needs 3*n_x; out: 2 values; *rule_switch is 1 when the slope rule switches.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue pchipU(float[] x, float[] y, float[] uY, float xq) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment workSeg = c.out(3 * n);
            MemorySegment res = c.out(2);
            MemorySegment flag = c.arenaLong();
            c.run("pchip_u", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), workSeg, (long) 3 * n, res, flag);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], flag.get(ValueLayout.JAVA_INT, 0) != 0);
        }
    }

    /**
     * PCHIP value with uncertainty of the table and of xq; out: 2 values; *rule_switch as for pchip_u.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @param uXq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue pchipUXq(float[] x, float[] y, float[] uY, float xq, float uXq) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment workSeg = c.out(3 * n);
            MemorySegment res = c.out(2);
            MemorySegment flag = c.arenaLong();
            c.run("pchip_u_xq", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), c.scalar(uXq), workSeg, (long) 3 * n, res, flag);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], flag.get(ValueLayout.JAVA_INT, 0) != 0);
        }
    }

    /**
     * Akima value with uncertainty; work needs 3*n_x; out: 2 values; *rule_switch is 1 when the slope rule switches.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue akimaU(float[] x, float[] y, float[] uY, float xq) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment workSeg = c.out(3 * n);
            MemorySegment res = c.out(2);
            MemorySegment flag = c.arenaLong();
            c.run("akima_u", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), workSeg, (long) 3 * n, res, flag);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], flag.get(ValueLayout.JAVA_INT, 0) != 0);
        }
    }

    /**
     * Akima value with uncertainty of the table and of xq; out: 2 values; *rule_switch as for akima_u.
     *
     * @param x an array of numbers
     * @param y an array of numbers
     * @param uY an array of numbers
     * @param xq a number
     * @param uXq a number
     * @return the value, its uncertainty and the rule switch
     */
    public static UncertainValue akimaUXq(float[] x, float[] y, float[] uY, float xq, float uXq) {
        try (Call c = new Call(true)) {
            int n = x.length;
            MemorySegment workSeg = c.out(3 * n);
            MemorySegment res = c.out(2);
            MemorySegment flag = c.arenaLong();
            c.run("akima_u_xq", c.in(x), (long) x.length, c.in(y), (long) y.length, c.in(uY), (long) uY.length, c.scalar(xq), c.scalar(uXq), workSeg, (long) 3 * n, res, flag);
            double[] r = c.readDoubles(res, 2);
            return new UncertainValue(r[0], r[1], flag.get(ValueLayout.JAVA_INT, 0) != 0);
        }
    }
}
