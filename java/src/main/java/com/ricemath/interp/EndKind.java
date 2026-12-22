package com.ricemath.interp;

/** The rule for how a cubic spline ends. */
public enum EndKind {
    /** The not-a-knot rule. */
    NOT_A_KNOT,
    /** No bend at the ends. */
    NATURAL,
    /** You give the slopes at the ends. */
    CLAMPED,
    /** You give the second derivatives at the ends. */
    SECOND_DERIVATIVE
}
