package com.ricemath.interp;

/**
 * The B-spline basis functions that are not 0 at a point, and the span of the point.
 *
 * @param values the basis values (for derivatives: row r holds the derivative of order r)
 * @param span the index of the knot interval that holds the point
 */
public record Basis(double[] values, int span) {
}
