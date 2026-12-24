package com.ricemath.interp;

/**
 * The result of a smoothing spline.
 *
 * @param fit the fitted values at the knots
 * @param slopes the slopes of the spline at the knots
 * @param lambda the smoothing parameter that was used
 * @param edf the effective degrees of freedom
 * @param sse the weighted squared error
 */
public record Smoothing(double[] fit, double[] slopes, double lambda, double edf, double sse) {
}
