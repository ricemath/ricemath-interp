package com.ricemath.interp;

/**
 * The result of a radial basis function fit.
 *
 * @param coefficients the weights of the points, then the tail
 * @param condition the condition estimate of the system
 */
public record RbfFit(double[] coefficients, double condition) {
}
