package com.ricemath.interp;

/**
 * A value and its partial derivatives.
 *
 * @param value the value at the point
 * @param gradient the partial derivative along each axis
 */
public record Gradient(double value, double[] gradient) {
}
