package com.ricemath.interp;

/**
 * The result of a basis call with {@code float} arrays.
 *
 * @param values the basis values (for derivatives: row r holds the derivative of order r)
 * @param span the index of the knot interval that holds the point
 */
public record BasisF32(float[] values, int span) {
}
