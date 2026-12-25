package com.ricemath.interp;

import java.lang.foreign.Arena;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.reflect.Array;
import java.util.ArrayList;
import java.util.List;

/** One call: a confined arena, the error detail and the helpers that fill memory. */
final class Call implements AutoCloseable {
    private static final int DETAIL_SIZE = 208;
    private static final MemoryLayout END64 = MemoryLayout.structLayout(ValueLayout.JAVA_INT,
            MemoryLayout.paddingLayout(4), ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE);
    private static final MemoryLayout END32 = MemoryLayout.structLayout(ValueLayout.JAVA_INT,
            ValueLayout.JAVA_FLOAT, ValueLayout.JAVA_FLOAT);

    /** Part of the error detail. */
    private final Arena arena = Arena.ofConfined();
    /** Part of the error detail. */
    private final MemorySegment detail = arena.allocate(DETAIL_SIZE, 8);
    final boolean f32;

    Call(boolean f32) {
        this.f32 = f32;
    }

    @Override
    public void close() {
        arena.close();
    }

    static void same(String field, Object array, int n) {
        int got = Array.getLength(array);
        if (got != n) {
            throw new InterpException(ErrorKind.LENGTH_MISMATCH, field,
                    "expected " + n + " numbers, found " + got);
        }
    }

    MemorySegment in(Object array) {
        int n = Array.getLength(array);
        if (f32) {
            MemorySegment s = arena.allocate(Math.max(4L * n, 4), 4);
            MemorySegment.copy((float[]) array, 0, s, ValueLayout.JAVA_FLOAT, 0, n);
            return s;
        }
        MemorySegment s = arena.allocate(Math.max(8L * n, 8), 8);
        MemorySegment.copy((double[]) array, 0, s, ValueLayout.JAVA_DOUBLE, 0, n);
        return s;
    }

    MemorySegment out(long count) {
        long size = f32 ? 4 : 8;
        return arena.allocate(Math.max(size * count, size), 8);
    }

    Object read(MemorySegment s, int n) {
        if (f32) {
            float[] r = new float[n];
            MemorySegment.copy(s, ValueLayout.JAVA_FLOAT, 0, r, 0, n);
            return r;
        }
        double[] r = new double[n];
        MemorySegment.copy(s, ValueLayout.JAVA_DOUBLE, 0, r, 0, n);
        return r;
    }

    double[] readDoubles(MemorySegment s, int n) {
        Object r = read(s, n);
        if (r instanceof double[] d) {
            return d;
        }
        float[] f = (float[]) r;
        double[] d = new double[n];
        for (int i = 0; i < n; i++) {
            d[i] = f[i];
        }
        return d;
    }

    MemorySegment arenaLongs(int n) {
        return arena.allocate(8L * Math.max(n, 1), 8);
    }

    MemorySegment arenaLong() {
        return arena.allocate(8, 8);
    }

    Object scalar(double v) {
        return f32 ? (Object) Float.valueOf((float) v) : (Object) Double.valueOf(v);
    }

    MemorySegment curve(Object x, Object y, Object d, Extrapolate ext) {
        int n = Array.getLength(x);
        same("y", y, n);
        if (d != null) {
            same("d", d, n);
        }
        MemorySegment s = arena.allocate(40, 8);
        s.set(ValueLayout.ADDRESS, 0, in(x));
        s.set(ValueLayout.ADDRESS, 8, in(y));
        s.set(ValueLayout.ADDRESS, 16, d == null ? MemorySegment.NULL : in(d));
        s.set(ValueLayout.JAVA_LONG, 24, n);
        s.set(ValueLayout.JAVA_INT, 32, ext.value);
        return s;
    }

    MemorySegment grid(Object x, Object y, Object z) {
        int nx = Array.getLength(x);
        int ny = Array.getLength(y);
        same("z", z, Math.multiplyExact(nx, ny));
        MemorySegment s = arena.allocate(40, 8);
        s.set(ValueLayout.ADDRESS, 0, in(x));
        s.set(ValueLayout.JAVA_LONG, 8, nx);
        s.set(ValueLayout.ADDRESS, 16, in(y));
        s.set(ValueLayout.JAVA_LONG, 24, ny);
        s.set(ValueLayout.ADDRESS, 32, in(z));
        return s;
    }

    Native.ByValue end(End e) {
        if (f32) {
            MemorySegment s = arena.allocate(12, 4);
            s.set(ValueLayout.JAVA_INT, 0, e.kind().ordinal());
            s.set(ValueLayout.JAVA_FLOAT, 4, (float) e.left());
            s.set(ValueLayout.JAVA_FLOAT, 8, (float) e.right());
            return new Native.ByValue(s, END32);
        }
        MemorySegment s = arena.allocate(24, 8);
        s.set(ValueLayout.JAVA_INT, 0, e.kind().ordinal());
        s.set(ValueLayout.JAVA_DOUBLE, 8, e.left());
        s.set(ValueLayout.JAVA_DOUBLE, 16, e.right());
        return new Native.ByValue(s, END64);
    }

    /** Call the C function; the name gets the suffix _f32 for the float form. Throws on a failure code. */
    void run(String name, Object... args) {
        List<Object> all = new ArrayList<>(List.of(args));
        all.add(detail);
        int code = Native.callInt("rm_interp_" + name + (f32 ? "_f32" : ""), all.toArray());
        if (code != 0) {
            throw failure(code);
        }
    }

    private InterpException failure(int code) {
        ErrorKind kind = ErrorKind.fromC(code & 0xFF);
        int position = (code >> 8) - 1;
        int set = detail.get(ValueLayout.JAVA_INT, 4);
        long[] counts = {detail.get(ValueLayout.JAVA_LONG, 8), detail.get(ValueLayout.JAVA_LONG, 16),
            detail.get(ValueLayout.JAVA_LONG, 24)};
        double[] values = {detail.get(ValueLayout.JAVA_DOUBLE, 32), detail.get(ValueLayout.JAVA_DOUBLE, 40)};
        return new InterpException(kind, position, set, counts, values, detail.getString(48), detail.getString(80));
    }
}
