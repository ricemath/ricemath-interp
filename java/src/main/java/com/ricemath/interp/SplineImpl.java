package com.ricemath.interp;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.reflect.Array;

/** The calls of the B-spline and smoothing-spline functions; Interp has the public methods. */
final class SplineImpl {
    private SplineImpl() {
    }

    private static boolean f32(Object a) {
        return a instanceof float[];
    }

    private static long size(long a) {
        return a;
    }

    static Object[] basis(String fn, Object t, int k, double x, int order, boolean derivs) {
        int len = derivs ? (order + 1) * (k + 1) : k + 1;
        try (Call c = new Call(f32(t))) {
            MemorySegment out = c.out(len);
            MemorySegment span = c.arenaLong();
            if (derivs) {
                c.run(fn, c.in(t), size(Array.getLength(t)), size(k), c.scalar(x), size(order), out, size(len), span);
            } else {
                c.run(fn, c.in(t), size(Array.getLength(t)), size(k), c.scalar(x), out, size(len), span);
            }
            return new Object[] {c.read(out, len), (int) span.get(ValueLayout.JAVA_LONG, 0)};
        }
    }

    static double scalar(String fn, Object t, Object c0, int k, double a, Long order, Extrapolate ext, Double b) {
        try (Call c = new Call(f32(t))) {
            Call.same("c", c0, Math.max(Array.getLength(t) - k - 1, 0));
            MemorySegment out = c.out(1);
            java.util.ArrayList<Object> args = new java.util.ArrayList<>();
            args.add(c.in(t));
            args.add(size(Array.getLength(t)));
            args.add(c.in(c0));
            args.add(size(Array.getLength(c0)));
            args.add(size(k));
            args.add(c.scalar(a));
            if (order != null) {
                args.add(order);
                args.add(ext.value);
            }
            if (b != null) {
                args.add(c.scalar(b));
            }
            args.add(out);
            c.run(fn, args.toArray());
            return c.readDoubles(out, 1)[0];
        }
    }

    static Object[] insertKnot(Object t, Object c0, int k, double x) {
        int nt = Array.getLength(t);
        int nc = Array.getLength(c0);
        try (Call c = new Call(f32(t))) {
            MemorySegment to = c.out(nt + 1L);
            MemorySegment co = c.out(nc + 1L);
            c.run("bspline_insert_knot", c.in(t), size(nt), c.in(c0), size(nc), size(k), c.scalar(x), to,
                    size(nt + 1L), co, size(nc + 1L));
            return new Object[] {c.read(to, nt + 1), c.read(co, nc + 1)};
        }
    }

    /** Fit with given knots (t != null) by interpolation or least squares. */
    static Object withKnots(String fn, Object t, Object x, Object y, int k) {
        int n = Array.getLength(x);
        int nt = Array.getLength(t);
        int nc = Math.max(nt - k - 1, 0);
        try (Call c = new Call(f32(t))) {
            Call.same("y", y, n);
            MemorySegment co = c.out(nc);
            long work = (long) nc * (3L * k + 2);
            c.run(fn, c.in(t), size(nt), c.in(x), c.in(y), size(n), size(k), co, size(nc), c.out(work), size(work));
            return c.read(co, nc);
        }
    }

    static Object[] interpolate(Object x, Object y, int k, BsplineEnd end, Object left, Object right) {
        int n = Array.getLength(x);
        boolean notAKnot = end == BsplineEnd.NOT_A_KNOT;
        int nt = notAKnot ? n + k + 1 : n + 2 * k;
        int nc = notAKnot ? n : n + k - 1;
        try (Call c = new Call(f32(x))) {
            Call.same("y", y, n);
            MemorySegment to = c.out(nt);
            MemorySegment co = c.out(nc);
            long work = (long) Math.max(nc, 0) * (3L * k + 2);
            int nend = Array.getLength(left);
            Call.same("right", right, nend);
            c.run("bspline_interpolate_end", c.in(x), c.in(y), size(n), size(k), end.ordinal(), c.in(left),
                    c.in(right), size(nend), to, size(nt), co, size(nc), c.out(work), size(work));
            return new Object[] {c.read(to, nt), c.read(co, nc)};
        }
    }

    static Object[] smoothing(String fn, Object x, Object y, Object w, double param) {
        int n = Array.getLength(x);
        try (Call c = new Call(f32(x))) {
            Call.same("y", y, n);
            if (w != null) {
                Call.same("w", w, n);
            }
            MemorySegment fit = c.out(n);
            MemorySegment slopes = c.out(n);
            long work = 7L * n;
            MemorySegment info = c.out(3);
            c.run(fn, c.in(x), c.in(y), w == null ? MemorySegment.NULL : c.in(w), size(n), c.scalar(param), fit,
                    slopes, c.out(work), size(work), info);
            double[] r = c.readDoubles(info, 3);
            return new Object[] {c.read(fit, n), c.read(slopes, n), r[0], r[1], r[2]};
        }
    }
}
