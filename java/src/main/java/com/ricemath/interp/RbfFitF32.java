package com.ricemath.interp;

/**
 * The result of a fit with {@code float} arrays.
 *
 * @param coefficients the weights of the points, then the tail
 * @param condition the condition estimate of the system
 */
public record RbfFitF32(float[] coefficients, double condition) {
}
