package com.ricemath.interp;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.reflect.Array;

/** The calls of the AAA rational approximation; Interp has the public methods. */
final class AaaImpl {
    private AaaImpl() {
    }

    static Object fit(Object z, Object f, double tolerance, int maxDegree) {
        int n = Array.getLength(z);
        long nout = 3L * Math.max(maxDegree, 0);
        long nwork = Native.callLong("rm_interp_aaa_work_len", (long) n, (long) Math.max(maxDegree, 0));
        if (nout > Integer.MAX_VALUE || nwork < 0 || nwork > Integer.MAX_VALUE) {
            throw new InterpException(ErrorKind.INVALID_INPUT, "max_degree", "the size is too large");
        }
        try (Call c = new Call(z instanceof float[])) {
            Call.same("f", f, n);
            MemorySegment out = c.out(nout);
            MemorySegment m = c.arenaLong();
            c.run("aaa_fit", c.in(z), c.in(f), (long) n, c.scalar(tolerance), (long) maxDegree, out, nout,
                    c.out(nwork), nwork, m);
            return c.read(out, (int) (3 * m.get(ValueLayout.JAVA_LONG, 0)));
        }
    }

    static double eval(Object fit, double x) {
        try (Call c = new Call(fit instanceof float[])) {
            MemorySegment out = c.out(1);
            c.run("aaa_eval", c.in(fit), (long) Array.getLength(fit), c.scalar(x), out);
            return c.readDoubles(out, 1)[0];
        }
    }
}
