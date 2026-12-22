package com.ricemath.interp;

/** What to do for a point outside the knots. */
public enum Extrapolate {
    /** Give an error. */
    ERROR(0),
    /** Continue the end piece of the curve. Use with care. */
    END_PIECE(1);

    final int value;

    Extrapolate(int value) {
        this.value = value;
    }
}
