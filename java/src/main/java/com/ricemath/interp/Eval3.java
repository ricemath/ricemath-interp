package com.ricemath.interp;

/**
 * A value, its slope and its second derivative.
 *
 * @param value the value
 * @param derivative the slope
 * @param secondDerivative the second derivative
 */
public record Eval3(double value, double derivative, double secondDerivative) {
}
