package com.ricemath.interp;

import java.util.OptionalDouble;
import java.util.OptionalLong;

/** The error of a call: the kind and the fields of the error detail of the C library. */
public final class InterpException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    private static final int EXPECTED = 1;
    private static final int FOUND = 2;
    private static final int INDEX = 4;
    private static final int EXPECTED_VALUE = 8;
    private static final int FOUND_VALUE = 16;

    /** Part of the error detail. */
    private final ErrorKind kind;
    /** Part of the error detail. */
    private final int position;
    /** Part of the error detail. */
    private final String field;
    /** Part of the error detail. */
    private final String reason;
    /** Part of the error detail. */
    private final long[] counts;
    /** Part of the error detail. */
    private final double[] values;
    /** Part of the error detail. */
    private final int set;

    InterpException(ErrorKind kind, int position, int set, long[] counts, double[] values, String field, String reason) {
        super(kind + (field.isEmpty() ? "" : " (" + field + ")") + (reason.isEmpty() ? "" : ": " + reason));
        this.kind = kind;
        this.position = position;
        this.set = set;
        this.counts = counts;
        this.values = values;
        this.field = field;
        this.reason = reason;
    }

    InterpException(ErrorKind kind, String field, String reason) {
        this(kind, -1, 0, new long[3], new double[2], field, reason);
    }

    /**
     * Gives a value.
     *
     * @return the kind of the error
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Gives a value.
     *
     * @return the zero-based argument position in the C call, or -1 when there is none
     */
    public int position() {
        return position;
    }

    /**
     * Gives a value.
     *
     * @return the name of the input at fault, or an empty text
     */
    public String field() {
        return field;
    }

    /**
     * Gives a value.
     *
     * @return the reason in words, or an empty text
     */
    public String reason() {
        return reason;
    }

    /**
     * Gives a value.
     *
     * @return the number that the call expected, when it is set
     */
    public OptionalLong expected() {
        return (set & EXPECTED) != 0 ? OptionalLong.of(counts[0]) : OptionalLong.empty();
    }

    /**
     * Gives a value.
     *
     * @return the number that the call found, when it is set
     */
    public OptionalLong found() {
        return (set & FOUND) != 0 ? OptionalLong.of(counts[1]) : OptionalLong.empty();
    }

    /**
     * Gives a value.
     *
     * @return the index of the bad item, when it is set
     */
    public OptionalLong index() {
        return (set & INDEX) != 0 ? OptionalLong.of(counts[2]) : OptionalLong.empty();
    }

    /**
     * Gives a value.
     *
     * @return the value that the call expected, when it is set
     */
    public OptionalDouble expectedValue() {
        return (set & EXPECTED_VALUE) != 0 ? OptionalDouble.of(values[0]) : OptionalDouble.empty();
    }

    /**
     * Gives a value.
     *
     * @return the value that the call found, when it is set
     */
    public OptionalDouble foundValue() {
        return (set & FOUND_VALUE) != 0 ? OptionalDouble.of(values[1]) : OptionalDouble.empty();
    }
}
