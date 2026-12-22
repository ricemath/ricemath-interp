package com.ricemath.interp;

/**
 * A value and its slope.
 *
 * @param value the value
 * @param derivative the slope
 */
public record Eval2(double value, double derivative) {
}
