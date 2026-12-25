package com.ricemath.interp;

import java.lang.foreign.MemorySegment;
import java.lang.reflect.Array;

/** The calls of the Floater-Hormann rational functions; Interp has the public methods. */
final class RationalImpl {
    private RationalImpl() {
    }

    static Object weights(Object x, int d) {
        int n = Array.getLength(x);
        try (Call c = new Call(x instanceof float[])) {
            MemorySegment w = c.out(n);
            c.run("floater_hormann_weights", c.in(x), (long) n, (long) d, w);
            return c.read(w, n);
        }
    }

    /** Evaluate (kind 0), differentiate (kind 1) or do both steps in one call (kind 2). */
    static double eval(int kind, Object x, Object y, Object w, int d, double t, Extrapolate ext) {
        int n = Array.getLength(x);
        try (Call c = new Call(x instanceof float[])) {
            Call.same("y", y, n);
            MemorySegment out = c.out(1);
            if (kind == 2) {
                c.run("floater_hormann", c.in(x), c.in(y), (long) n, (long) d, c.out(n), c.scalar(t), ext.value, out);
            } else {
                Call.same("w", w, n);
                c.run(kind == 0 ? "barycentric_rational_eval" : "barycentric_rational_derivative", c.in(x), c.in(y),
                        c.in(w), (long) n, c.scalar(t), ext.value, out);
            }
            return c.readDoubles(out, 1)[0];
        }
    }
}
