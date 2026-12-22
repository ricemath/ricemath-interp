package com.ricemath.interp;

/**
 * An end condition of a cubic spline. The values {@code left} and {@code right} count only for
 * {@link EndKind#CLAMPED} (slopes) and {@link EndKind#SECOND_DERIVATIVE} (second derivatives).
 * A call with {@code float} arrays rounds them to {@code float}.
 *
 * @param kind the rule
 * @param left the value at the left end
 * @param right the value at the right end
 */
public record End(EndKind kind, double left, double right) {
    /**
     * Gives a value.
     *
     * @return the not-a-knot rule
     */
    public static End notAKnot() {
        return new End(EndKind.NOT_A_KNOT, 0, 0);
    }

    /**
     * Gives a value.
     *
     * @return the natural rule
     */
    public static End natural() {
        return new End(EndKind.NATURAL, 0, 0);
    }

    /**
     * Makes the clamped rule.
     *
     * @param left the slope at the left end
     * @param right the slope at the right end
     * @return the clamped rule
     */
    public static End clamped(double left, double right) {
        return new End(EndKind.CLAMPED, left, right);
    }

    /**
     * Makes the second-derivative rule.
     *
     * @param left the second derivative at the left end
     * @param right the second derivative at the right end
     * @return the second-derivative rule
     */
    public static End secondDerivative(double left, double right) {
        return new End(EndKind.SECOND_DERIVATIVE, left, right);
    }
}
