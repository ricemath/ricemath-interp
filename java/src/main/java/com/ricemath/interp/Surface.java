package com.ricemath.interp;

/**
 * The height of a surface and its slopes.
 *
 * @param value the height
 * @param dx the slope in the x direction
 * @param dy the slope in the y direction
 */
public record Surface(double value, double dx, double dy) {
}
