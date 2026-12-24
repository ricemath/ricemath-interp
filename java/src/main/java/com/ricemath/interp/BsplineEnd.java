package com.ricemath.interp;

/** The end condition of a B-spline interpolation. */
public enum BsplineEnd {
    /** The not-a-knot rule: n coefficients. */
    NOT_A_KNOT,
    /** The natural rule (odd degree only). */
    NATURAL,
    /** Given end derivatives (odd degree only). */
    CLAMPED
}
