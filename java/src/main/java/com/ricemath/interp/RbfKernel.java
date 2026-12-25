package com.ricemath.interp;

/** The kernel of a radial basis function fit. */
public enum RbfKernel {
    /** Thin-plate spline. */
    THIN_PLATE(0),
    /** Cubic, r cubed. */
    CUBIC(1),
    /** Gaussian; uses the shape. */
    GAUSSIAN(2),
    /** Multiquadric; uses the shape. */
    MULTIQUADRIC(3);

    final int value;

    RbfKernel(int value) {
        this.value = value;
    }
}
