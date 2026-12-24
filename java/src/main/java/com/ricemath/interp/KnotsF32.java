package com.ricemath.interp;

/**
 * Knots and coefficients of a B-spline (float arrays).
 *
 * @param t the knots
 * @param c the coefficients
 */
public record KnotsF32(float[] t, float[] c) {
}
