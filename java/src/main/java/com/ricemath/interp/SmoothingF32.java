package com.ricemath.interp;

/**
 * The result of a smoothing spline with {@code float} arrays; the numbers hold the float results exactly.
 *
 * @param fit the fitted values at the knots
 * @param slopes the slopes of the spline at the knots
 * @param lambda the smoothing parameter that was used
 * @param edf the effective degrees of freedom
 * @param sse the weighted squared error
 */
public record SmoothingF32(float[] fit, float[] slopes, double lambda, double edf, double sse) {
}
