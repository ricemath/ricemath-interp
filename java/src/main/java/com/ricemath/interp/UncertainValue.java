package com.ricemath.interp;

/**
 * A value with its uncertainty.
 *
 * @param value the value
 * @param uncertainty the standard uncertainty of the value
 * @param ruleSwitch true when the slope rule of PCHIP or Akima switches near the point; false for other methods
 */
public record UncertainValue(double value, double uncertainty, boolean ruleSwitch) {
}
