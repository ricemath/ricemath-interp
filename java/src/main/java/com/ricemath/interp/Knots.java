package com.ricemath.interp;

/**
 * Knots and coefficients of a B-spline.
 *
 * @param t the knots
 * @param c the coefficients
 */
public record Knots(double[] t, double[] c) {
}
