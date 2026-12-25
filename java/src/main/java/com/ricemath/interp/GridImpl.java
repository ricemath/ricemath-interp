package com.ricemath.interp;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.reflect.Array;

/** The calls of the grid and scattered-point functions; Interp has the public methods. */
final class GridImpl {
    private GridImpl() {
    }

    private static boolean f32(Object a) {
        return a instanceof float[] || a instanceof float[][];
    }

    private static int len(Object a) {
        return Array.getLength(a);
    }

    /** All axes one after the other, as double[] or float[]. */
    private static Object flat(Object axes, boolean single) {
        int total = 0;
        int n = len(axes);
        for (int i = 0; i < n; i++) {
            total += len(Array.get(axes, i));
        }
        Object all = single ? new float[total] : new double[total];
        int at = 0;
        for (int i = 0; i < n; i++) {
            Object a = Array.get(axes, i);
            System.arraycopy(a, 0, all, at, len(a));
            at += len(a);
        }
        return all;
    }

    private static MemorySegment lengths(Call c, Object axes) {
        int n = len(axes);
        MemorySegment s = c.out(0);
        MemorySegment l = c.arenaLongs(n);
        for (int i = 0; i < n; i++) {
            l.setAtIndex(ValueLayout.JAVA_LONG, i, len(Array.get(axes, i)));
        }
        return s.byteSize() == 0 ? l : l;
    }

    /** Value of the linear (kind 0), gradient (kind 1) or nearest (kind 2) function: result[0] is the value. */
    static Object[] nd(int kind, Object axes, Object z, Object p, Outside outside) {
        boolean single = f32(axes);
        int n = len(axes);
        try (Call c = new Call(single)) {
            MemorySegment out = c.out(1);
            MemorySegment lens = lengths(c, axes);
            Object[] head = {c.in(flat(axes, single)), lens, (long) n, c.in(z), (long) len(z), c.in(p),
                (long) len(p), outside.value, out};
            if (kind == 1) {
                MemorySegment grad = c.out(n);
                Object[] all = java.util.Arrays.copyOf(head, head.length + 2);
                all[head.length] = grad;
                all[head.length + 1] = (long) n;
                c.run("linear_nd_grad", all);
                return new Object[] {c.readDoubles(out, 1)[0], c.read(grad, n)};
            }
            c.run(kind == 0 ? "linear_nd" : "nearest_nd", head);
            return new Object[] {c.readDoubles(out, 1)[0]};
        }
    }

    /** The 4 values of linear3 (tricubic false) or tricubic (true; slopes is the array of slopes). */
    static Object three(boolean tricubic, Object x, Object y, Object w, Object z, Object slopes, Object p,
            Outside outside) {
        try (Call c = new Call(f32(x))) {
            MemorySegment out = c.out(4);
            Call.same("p", p, 3);
            if (tricubic) {
                c.run("tricubic", c.in(x), (long) len(x), c.in(y), (long) len(y), c.in(w), (long) len(w), c.in(z),
                        (long) len(z), c.in(slopes), (long) len(slopes), c.in(p), outside.value, out);
            } else {
                c.run("linear3", c.in(x), (long) len(x), c.in(y), (long) len(y), c.in(w), (long) len(w), c.in(z),
                        (long) len(z), c.in(p), outside.value, out);
            }
            return c.read(out, 4);
        }
    }

    static Object slopes(Object x, Object y, Object w, Object z) {
        long n = 7L * len(x) * len(y) * len(w);
        if (n > Integer.MAX_VALUE) {
            throw new InterpException(ErrorKind.INVALID_INPUT, "x", "the grid is too large");
        }
        try (Call c = new Call(f32(x))) {
            MemorySegment out = c.out(n);
            long work = 3L * Math.max(Math.max(len(x), len(y)), Math.max(len(w), 1));
            c.run("tricubic_slopes", c.in(x), (long) len(x), c.in(y), (long) len(y), c.in(w), (long) len(w), c.in(z),
                    (long) len(z), c.out(work), work, out, n);
            return c.read(out, (int) n);
        }
    }

    private static long help(String fn, RbfKernel kernel, int dim, long n) {
        try (Call c = new Call(false)) {
            return Native.callLong("rm_interp_rbf_" + fn + "_len", kernel.value, (long) dim, n);
        }
    }

    static Object[] fit(RbfKernel kernel, int dim, Object pts, Object y, double shape, double smoothing) {
        long n = len(y);
        long nc = help("coef", kernel, dim, n);
        long nw = help("work", kernel, dim, n);
        if (nc < 0 || nw < 0 || nc > Integer.MAX_VALUE || nw > Integer.MAX_VALUE) {
            throw new InterpException(ErrorKind.INVALID_INPUT, "n", "the number of points is too large");
        }
        try (Call c = new Call(f32(pts))) {
            MemorySegment coef = c.out(nc);
            MemorySegment cond = c.out(1);
            c.run("rbf_fit", kernel.value, (long) dim, c.in(pts), c.in(y), n, c.scalar(shape), c.scalar(smoothing),
                    c.out(nw), nw, coef, nc, cond);
            return new Object[] {c.read(coef, (int) nc), c.readDoubles(cond, 1)[0]};
        }
    }

    static double value(RbfKernel kernel, int dim, Object pts, Object coef, double shape, Object p) {
        try (Call c = new Call(f32(pts))) {
            MemorySegment out = c.out(1);
            long n = dim > 0 ? len(pts) / dim : 0;
            c.run("rbf_value", kernel.value, (long) dim, c.in(pts), n, c.in(coef), (long) len(coef),
                    c.scalar(shape), c.in(p), out);
            return c.readDoubles(out, 1)[0];
        }
    }

    static double idw(int dim, Object pts, Object y, int power, Object p) {
        try (Call c = new Call(f32(pts))) {
            MemorySegment out = c.out(1);
            c.run("idw_value", (long) dim, c.in(pts), c.in(y), (long) len(y), power, c.in(p), out);
            return c.readDoubles(out, 1)[0];
        }
    }
}
