package com.ricemath.interp;

/**
 * A value and its partial derivatives, from {@code float} arrays.
 *
 * @param value the value at the point
 * @param gradient the partial derivative along each axis
 */
public record GradientF32(double value, float[] gradient) {
}
