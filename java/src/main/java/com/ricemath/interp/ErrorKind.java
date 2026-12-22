package com.ricemath.interp;

/** The reason that the library gave no value. */
public enum ErrorKind {
    /** There are fewer points than the call needs. */
    TOO_FEW_POINTS(1),
    /** The knots do not increase. */
    NOT_INCREASING(2),
    /** A number is not finite. */
    NOT_FINITE(3),
    /** Two lists that must have the same length do not. */
    LENGTH_MISMATCH(4),
    /** A buffer is too short. */
    BUFFER_TOO_SHORT(5),
    /** An input is not valid. */
    INVALID_INPUT(6),
    /** A point is outside the grid and the rule is to give an error. */
    OUTSIDE_GRID(7),
    /** A result is too large for the number type. */
    OUT_OF_RANGE(8),
    /** A required pointer is null. */
    NULL_POINTER(9),
    /** The library stopped inside a call. */
    PANIC(10),
    /** The library gave a reason that this version does not know. */
    UNKNOWN_ERROR(11);

    /** Part of the error detail. */
    private final int value;

    ErrorKind(int value) {
        this.value = value;
    }

    static ErrorKind fromC(int kind) {
        for (ErrorKind k : values()) {
            if (k.value == kind) {
                return k;
            }
        }
        return UNKNOWN_ERROR;
    }
}
