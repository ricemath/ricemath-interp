// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.

@file:JvmName("InterpKt")

package com.ricemath.interp.kotlin

import com.ricemath.interp.Interp as JavaInterp

/**
 * Gives a value.
 *
 * @return the version text of the C library
 */
fun version(): String =
    JavaInterp.version()

/**
 * Name the kind of an error code of the C library.
 *
 * @param code an error code from the C library
 * @return the kind
 */
fun errorKind(code: Int): ErrorKind =
    JavaInterp.errorKind(code)

/**
 * Name the kind of an error code in words.
 *
 * @param code an error code from the C library
 * @return the name of the kind
 */
fun errorKindName(code: Int): String =
    JavaInterp.errorKindName(code)

/**
 * Name a status code in words.
 *
 * @param status a status code from the C library
 * @return the name of the status
 */
fun statusName(status: Int): String =
    JavaInterp.statusName(status)

/**
 * Length of the work array for B-spline fits.
 *
 * @param nCoef the coefficient count, as an unsigned long
 * @param k the degree, as an unsigned long
 * @return the unsigned C size as a long; -1 on overflow
 */
fun bsplineWorkLen(nCoef: Long, k: Long): Long =
    JavaInterp.bsplineWorkLen(nCoef, k)

/**
 * Length of the work array for smoothing splines.
 *
 * @param n the point count, as an unsigned long
 * @return the unsigned C size as a long; -1 on overflow
 */
fun smoothingSplineWorkLen(n: Long): Long =
    JavaInterp.smoothingSplineWorkLen(n)

/**
 * Number of slope values for a tricubic grid.
 *
 * @param nx the x axis length, as an unsigned long
 * @param ny the y axis length, as an unsigned long
 * @param nw the third axis length, as an unsigned long
 * @return the unsigned C size as a long; -1 on overflow
 */
fun tricubicSlopesLen(nx: Long, ny: Long, nw: Long): Long =
    JavaInterp.tricubicSlopesLen(nx, ny, nw)

/**
 * Number of polynomial tail coefficients for an RBF kernel.
 *
 * @param kernel the kernel
 * @param dim the dimension, as an unsigned long
 * @return the unsigned C size as a long; -1 on overflow
 */
fun rbfTailLen(kernel: RbfKernel, dim: Long): Long =
    JavaInterp.rbfTailLen(kernel, dim)

/**
 * Number of coefficients for an RBF fit, including the polynomial tail.
 *
 * @param kernel the kernel
 * @param dim the dimension, as an unsigned long
 * @param n the point count, as an unsigned long
 * @return the unsigned C size as a long; -1 on overflow
 */
fun rbfCoefLen(kernel: RbfKernel, dim: Long, n: Long): Long =
    JavaInterp.rbfCoefLen(kernel, dim, n)

/**
 * Length of the work array for an RBF fit.
 *
 * @param kernel the kernel
 * @param dim the dimension, as an unsigned long
 * @param n the point count, as an unsigned long
 * @return the unsigned C size as a long; -1 on overflow
 */
fun rbfWorkLen(kernel: RbfKernel, dim: Long, n: Long): Long =
    JavaInterp.rbfWorkLen(kernel, dim, n)

/**
 * Slopes of a cubic spline.
 *
 * @param x the knots
 * @param y the values
 * @param end the end condition
 * @return the slope at each knot
 */
fun cubicSplineSlopes(x: DoubleArray, y: DoubleArray, end: End = End.notAKnot()): DoubleArray =
    JavaInterp.cubicSplineSlopes(x, y, end)

/**
 * Slopes of a cubic spline.
 *
 * @param x the knots
 * @param y the values
 * @param end the end condition
 * @return the slope at each knot
 */
fun cubicSplineSlopes(x: FloatArray, y: FloatArray, end: End = End.notAKnot()): FloatArray =
    JavaInterp.cubicSplineSlopes(x, y, end)

/**
 * Slopes of a periodic cubic spline.
 *
 * @param x the knots
 * @param y the values
 * @return the slope at each knot
 */
fun periodicSplineSlopes(x: DoubleArray, y: DoubleArray): DoubleArray =
    JavaInterp.periodicSplineSlopes(x, y)

/**
 * Slopes of a periodic cubic spline.
 *
 * @param x the knots
 * @param y the values
 * @return the slope at each knot
 */
fun periodicSplineSlopes(x: FloatArray, y: FloatArray): FloatArray =
    JavaInterp.periodicSplineSlopes(x, y)

/**
 * Slopes of a PCHIP curve.
 *
 * @param x the knots
 * @param y the values
 * @return the slope at each knot
 */
fun pchipSlopes(x: DoubleArray, y: DoubleArray): DoubleArray =
    JavaInterp.pchipSlopes(x, y)

/**
 * Slopes of a PCHIP curve.
 *
 * @param x the knots
 * @param y the values
 * @return the slope at each knot
 */
fun pchipSlopes(x: FloatArray, y: FloatArray): FloatArray =
    JavaInterp.pchipSlopes(x, y)

/**
 * Slopes of an Akima curve.
 *
 * @param x the knots
 * @param y the values
 * @return the slope at each knot
 */
fun akimaSlopes(x: DoubleArray, y: DoubleArray): DoubleArray =
    JavaInterp.akimaSlopes(x, y)

/**
 * Slopes of an Akima curve.
 *
 * @param x the knots
 * @param y the values
 * @return the slope at each knot
 */
fun akimaSlopes(x: FloatArray, y: FloatArray): FloatArray =
    JavaInterp.akimaSlopes(x, y)

/**
 * Slopes of a modified Akima curve.
 *
 * @param x the knots
 * @param y the values
 * @return the slope at each knot
 */
fun makimaSlopes(x: DoubleArray, y: DoubleArray): DoubleArray =
    JavaInterp.makimaSlopes(x, y)

/**
 * Slopes of a modified Akima curve.
 *
 * @param x the knots
 * @param y the values
 * @return the slope at each knot
 */
fun makimaSlopes(x: FloatArray, y: FloatArray): FloatArray =
    JavaInterp.makimaSlopes(x, y)

/**
 * Check that a list of knots is good to use.
 *
 * @param x the knots
 * @param minPoints the least number of knots that you accept
 */
fun checkGrid(x: DoubleArray, minPoints: Long): Unit =
    JavaInterp.checkGrid(x, minPoints)

/**
 * Check that a list of knots is good to use.
 *
 * @param x the knots
 * @param minPoints the least number of knots that you accept
 */
fun checkGrid(x: FloatArray, minPoints: Long): Unit =
    JavaInterp.checkGrid(x, minPoints)

/**
 * Check that every value is a finite number.
 *
 * @param v the values
 */
fun checkValues(v: DoubleArray): Unit =
    JavaInterp.checkValues(v)

/**
 * Check that every value is a finite number.
 *
 * @param v the values
 */
fun checkValues(v: FloatArray): Unit =
    JavaInterp.checkValues(v)

/**
 * Find the piece of the grid that holds a point.
 *
 * @param x the knots
 * @param t the point
 * @return the index of the piece, counted from 0
 */
fun findInterval(x: DoubleArray, t: Double): Long =
    JavaInterp.findInterval(x, t)

/**
 * Find the piece of the grid that holds a point.
 *
 * @param x the knots
 * @param t the point
 * @return the index of the piece, counted from 0
 */
fun findInterval(x: FloatArray, t: Float): Long =
    JavaInterp.findInterval(x, t)

/**
 * Value and slope of a broken line.
 *
 * @param x the knots
 * @param y the values
 * @param ext what to do outside the knots
 * @param t the point
 * @return the value and the slope
 */
fun linearEval(
    x: DoubleArray,
    y: DoubleArray,
    ext: Extrapolate = Extrapolate.ERROR,
    t: Double,
): Eval2 =
    JavaInterp.linearEval(x, y, ext, t)

/**
 * Value and slope of a broken line.
 *
 * @param x the knots
 * @param y the values
 * @param ext what to do outside the knots
 * @param t the point
 * @return the value and the slope
 */
fun linearEval(
    x: FloatArray,
    y: FloatArray,
    ext: Extrapolate = Extrapolate.ERROR,
    t: Float,
): Eval2 =
    JavaInterp.linearEval(x, y, ext, t)

/**
 * Area under a broken line.
 *
 * @param x the knots
 * @param y the values
 * @param ext what to do outside the knots
 * @param a the start of the range
 * @param b the end of the range
 * @return the integral from a to b
 */
fun linearIntegral(
    x: DoubleArray,
    y: DoubleArray,
    ext: Extrapolate = Extrapolate.ERROR,
    a: Double,
    b: Double,
): Double =
    JavaInterp.linearIntegral(x, y, ext, a, b)

/**
 * Area under a broken line.
 *
 * @param x the knots
 * @param y the values
 * @param ext what to do outside the knots
 * @param a the start of the range
 * @param b the end of the range
 * @return the integral from a to b
 */
fun linearIntegral(
    x: FloatArray,
    y: FloatArray,
    ext: Extrapolate = Extrapolate.ERROR,
    a: Float,
    b: Float,
): Double =
    JavaInterp.linearIntegral(x, y, ext, a, b)

/**
 * Value, slope and second derivative of a piecewise cubic curve.
 *
 * @param x the knots
 * @param y the values
 * @param d the slopes at the knots
 * @param ext what to do outside the knots
 * @param t the point
 * @return the value, the slope and the second derivative
 */
fun cubicEval(
    x: DoubleArray,
    y: DoubleArray,
    d: DoubleArray,
    ext: Extrapolate = Extrapolate.ERROR,
    t: Double,
): Eval3 =
    JavaInterp.cubicEval(x, y, d, ext, t)

/**
 * Value, slope and second derivative of a piecewise cubic curve.
 *
 * @param x the knots
 * @param y the values
 * @param d the slopes at the knots
 * @param ext what to do outside the knots
 * @param t the point
 * @return the value, the slope and the second derivative
 */
fun cubicEval(
    x: FloatArray,
    y: FloatArray,
    d: FloatArray,
    ext: Extrapolate = Extrapolate.ERROR,
    t: Float,
): Eval3 =
    JavaInterp.cubicEval(x, y, d, ext, t)

/**
 * Area under a piecewise cubic curve.
 *
 * @param x the knots
 * @param y the values
 * @param d the slopes at the knots
 * @param ext what to do outside the knots
 * @param a the start of the range
 * @param b the end of the range
 * @return the integral from a to b
 */
fun cubicIntegral(
    x: DoubleArray,
    y: DoubleArray,
    d: DoubleArray,
    ext: Extrapolate = Extrapolate.ERROR,
    a: Double,
    b: Double,
): Double =
    JavaInterp.cubicIntegral(x, y, d, ext, a, b)

/**
 * Area under a piecewise cubic curve.
 *
 * @param x the knots
 * @param y the values
 * @param d the slopes at the knots
 * @param ext what to do outside the knots
 * @param a the start of the range
 * @param b the end of the range
 * @return the integral from a to b
 */
fun cubicIntegral(
    x: FloatArray,
    y: FloatArray,
    d: FloatArray,
    ext: Extrapolate = Extrapolate.ERROR,
    a: Float,
    b: Float,
): Double =
    JavaInterp.cubicIntegral(x, y, d, ext, a, b)

/**
 * Values of a broken line at many sorted points.
 *
 * @param x the knots
 * @param y the values
 * @param ext what to do outside the knots
 * @param t the points, sorted from small to large
 * @return the value at each point
 */
fun linearValuesSorted(
    x: DoubleArray,
    y: DoubleArray,
    ext: Extrapolate = Extrapolate.ERROR,
    t: DoubleArray,
): DoubleArray =
    JavaInterp.linearValuesSorted(x, y, ext, t)

/**
 * Values of a broken line at many sorted points.
 *
 * @param x the knots
 * @param y the values
 * @param ext what to do outside the knots
 * @param t the points, sorted from small to large
 * @return the value at each point
 */
fun linearValuesSorted(
    x: FloatArray,
    y: FloatArray,
    ext: Extrapolate = Extrapolate.ERROR,
    t: FloatArray,
): FloatArray =
    JavaInterp.linearValuesSorted(x, y, ext, t)

/**
 * Values of a piecewise cubic curve at many sorted points.
 *
 * @param x the knots
 * @param y the values
 * @param d the slopes at the knots
 * @param ext what to do outside the knots
 * @param t the points, sorted from small to large
 * @return the value at each point
 */
fun cubicValuesSorted(
    x: DoubleArray,
    y: DoubleArray,
    d: DoubleArray,
    ext: Extrapolate = Extrapolate.ERROR,
    t: DoubleArray,
): DoubleArray =
    JavaInterp.cubicValuesSorted(x, y, d, ext, t)

/**
 * Values of a piecewise cubic curve at many sorted points.
 *
 * @param x the knots
 * @param y the values
 * @param d the slopes at the knots
 * @param ext what to do outside the knots
 * @param t the points, sorted from small to large
 * @return the value at each point
 */
fun cubicValuesSorted(
    x: FloatArray,
    y: FloatArray,
    d: FloatArray,
    ext: Extrapolate = Extrapolate.ERROR,
    t: FloatArray,
): FloatArray =
    JavaInterp.cubicValuesSorted(x, y, d, ext, t)

/**
 * Height of a surface by bilinear interpolation. Element `z[i * y.length + j]` belongs to
 * `(x[i], y[j])`.
 *
 * @param x the knots in the first direction
 * @param y the knots in the second direction
 * @param z the values, `x.length * y.length` numbers
 * @param px the point, first direction
 * @param py the point, second direction
 * @param ext what to do outside the knots
 * @return the height and the two slopes
 */
fun bilinear(
    x: DoubleArray,
    y: DoubleArray,
    z: DoubleArray,
    px: Double,
    py: Double,
    ext: Extrapolate = Extrapolate.ERROR,
): Surface =
    JavaInterp.bilinear(x, y, z, px, py, ext)

/**
 * Height of a surface by bilinear interpolation.
 *
 * @param x the knots in the first direction
 * @param y the knots in the second direction
 * @param z the values, `x.length * y.length` numbers
 * @param px the point, first direction
 * @param py the point, second direction
 * @param ext what to do outside the knots
 * @return the height and the two slopes
 */
fun bilinear(
    x: FloatArray,
    y: FloatArray,
    z: FloatArray,
    px: Float,
    py: Float,
    ext: Extrapolate = Extrapolate.ERROR,
): Surface =
    JavaInterp.bilinear(x, y, z, px, py, ext)

/**
 * Slopes for bicubic interpolation: the blocks zx, zy and zxy, each `x.length * y.length` numbers.
 *
 * @param x the knots in the first direction
 * @param y the knots in the second direction
 * @param z the values, `x.length * y.length` numbers
 * @return the slopes, three blocks
 */
fun bicubicSlopes(x: DoubleArray, y: DoubleArray, z: DoubleArray): DoubleArray =
    JavaInterp.bicubicSlopes(x, y, z)

/**
 * Slopes for bicubic interpolation: the blocks zx, zy and zxy, each `x.length * y.length` numbers.
 *
 * @param x the knots in the first direction
 * @param y the knots in the second direction
 * @param z the values, `x.length * y.length` numbers
 * @return the slopes, three blocks
 */
fun bicubicSlopes(x: FloatArray, y: FloatArray, z: FloatArray): FloatArray =
    JavaInterp.bicubicSlopes(x, y, z)

/**
 * Height of a surface by bicubic interpolation.
 *
 * @param x the knots in the first direction
 * @param y the knots in the second direction
 * @param z the values, `x.length * y.length` numbers
 * @param slopes the result of [.bicubicSlopes(double[], double[], double[])]
 * @param px the point, first direction
 * @param py the point, second direction
 * @param ext what to do outside the knots
 * @return the height and the two slopes
 */
fun bicubic(
    x: DoubleArray,
    y: DoubleArray,
    z: DoubleArray,
    slopes: DoubleArray,
    px: Double,
    py: Double,
    ext: Extrapolate = Extrapolate.ERROR,
): Surface =
    JavaInterp.bicubic(x, y, z, slopes, px, py, ext)

/**
 * Height of a surface by bicubic interpolation.
 *
 * @param x the knots in the first direction
 * @param y the knots in the second direction
 * @param z the values, `x.length * y.length` numbers
 * @param slopes the result of [.bicubicSlopes(float[], float[], float[])]
 * @param px the point, first direction
 * @param py the point, second direction
 * @param ext what to do outside the knots
 * @return the height and the two slopes
 */
fun bicubic(
    x: FloatArray,
    y: FloatArray,
    z: FloatArray,
    slopes: FloatArray,
    px: Float,
    py: Float,
    ext: Extrapolate = Extrapolate.ERROR,
): Surface =
    JavaInterp.bicubic(x, y, z, slopes, px, py, ext)

/**
 * The B-spline basis functions of degree k that are not 0 at x.
 *
 * @param t the knots
 * @param k the degree, 0 to 7
 * @param x the point
 * @return the values and the span
 */
fun bsplineBasis(t: DoubleArray, k: Int, x: Double): Basis =
    JavaInterp.bsplineBasis(t, k, x)

/**
 * The basis functions and their derivatives of orders 0 to order.
 *
 * @param t the knots
 * @param k the degree, 0 to 7
 * @param x the point
 * @param order the highest derivative order
 * @return the values (row r holds the derivative of order r) and the span
 */
fun bsplineBasisDerivs(t: DoubleArray, k: Int, x: Double, order: Int): Basis =
    JavaInterp.bsplineBasisDerivs(t, k, x, order)

/**
 * The value of a B-spline at x.
 *
 * @param t the knots
 * @param c the coefficients
 * @param k the degree, 0 to 7
 * @param x the point
 * @return the value
 */
fun bsplineValue(t: DoubleArray, c: DoubleArray, k: Int, x: Double): Double =
    JavaInterp.bsplineValue(t, c, k, x)

/**
 * The derivative of a B-spline at x.
 *
 * @param t the knots
 * @param c the coefficients
 * @param k the degree, 0 to 7
 * @param x the point
 * @param order the derivative order
 * @param ext what to do outside the knots
 * @return the derivative
 */
fun bsplineDerivative(
    t: DoubleArray,
    c: DoubleArray,
    k: Int,
    x: Double,
    order: Int,
    ext: Extrapolate = Extrapolate.ERROR,
): Double =
    JavaInterp.bsplineDerivative(t, c, k, x, order, ext)

/**
 * The integral of a B-spline from a to b.
 *
 * @param t the knots
 * @param c the coefficients
 * @param k the degree, 0 to 7
 * @param a the start
 * @param b the end
 * @return the integral
 */
fun bsplineIntegral(t: DoubleArray, c: DoubleArray, k: Int, a: Double, b: Double): Double =
    JavaInterp.bsplineIntegral(t, c, k, a, b)

/**
 * Insert the knot x without a change of the curve.
 *
 * @param t the knots
 * @param c the coefficients
 * @param k the degree, 0 to 7
 * @param x the new knot
 * @return the new knots and coefficients
 */
fun bsplineInsertKnot(t: DoubleArray, c: DoubleArray, k: Int, x: Double): Knots =
    JavaInterp.bsplineInsertKnot(t, c, k, x)

/**
 * The coefficients of the B-spline with the given knots that passes through the points.
 *
 * @param t the knots
 * @param x the points
 * @param y the values
 * @param k the degree, 0 to 7
 * @return the coefficients
 */
fun bsplineInterpolateKnots(t: DoubleArray, x: DoubleArray, y: DoubleArray, k: Int): DoubleArray =
    JavaInterp.bsplineInterpolateKnots(t, x, y, k)

/**
 * Interpolate the points with a B-spline of degree k and not-a-knot ends.
 *
 * @param x the points, increasing
 * @param y the values
 * @param k the degree, 0 to 7
 * @return the knots and coefficients
 */
fun bsplineInterpolate(x: DoubleArray, y: DoubleArray, k: Int): Knots =
    JavaInterp.bsplineInterpolate(x, y, k)

/**
 * Interpolate the points with a B-spline and an end condition.
 *
 * @param x the points, increasing
 * @param y the values
 * @param k the degree, 0 to 7
 * @param end the end condition
 * @param left for CLAMPED: (k-1)/2 end derivatives at the left; else empty
 * @param right for CLAMPED: (k-1)/2 end derivatives at the right; else empty
 * @return the knots and coefficients
 */
fun bsplineInterpolateEnd(
    x: DoubleArray,
    y: DoubleArray,
    k: Int,
    end: BsplineEnd = BsplineEnd.NOT_A_KNOT,
    left: DoubleArray,
    right: DoubleArray,
): Knots =
    JavaInterp.bsplineInterpolateEnd(x, y, k, end, left, right)

/**
 * The least-squares B-spline with the given knots for the points.
 *
 * @param t the knots
 * @param x the points
 * @param y the values
 * @param k the degree, 0 to 7
 * @return the coefficients
 */
fun bsplineLeastSquares(t: DoubleArray, x: DoubleArray, y: DoubleArray, k: Int): DoubleArray =
    JavaInterp.bsplineLeastSquares(t, x, y, k)

/**
 * A natural cubic smoothing spline with the smoothing parameter lambda.
 *
 * @param x the points, strictly increasing, at least 3
 * @param y the values
 * @param w the weights above 0, or null for unit weights
 * @param lambda the smoothing parameter, 0 or more
 * @return the fitted values, the slopes, lambda, the effective degrees of freedom and the squared error
 */
fun smoothingSplineLambda(
    x: DoubleArray,
    y: DoubleArray,
    w: DoubleArray,
    lambda: Double,
): Smoothing =
    JavaInterp.smoothingSplineLambda(x, y, w, lambda)

/**
 * A natural cubic smoothing spline with a given weighted squared error.
 *
 * @param x the points, strictly increasing, at least 3
 * @param y the values
 * @param w the weights above 0, or null for unit weights
 * @param target the weighted squared error to reach
 * @return the fitted values, the slopes, lambda, the effective degrees of freedom and the squared error
 */
fun smoothingSplineSse(
    x: DoubleArray,
    y: DoubleArray,
    w: DoubleArray,
    target: Double,
): Smoothing =
    JavaInterp.smoothingSplineSse(x, y, w, target)

/**
 * A natural cubic smoothing spline with lambda chosen by generalized cross-validation.
 *
 * @param x the points, strictly increasing, at least 3
 * @param y the values
 * @param w the weights above 0, or null for unit weights
 * @return the fitted values, the slopes, lambda, the effective degrees of freedom and the squared error
 */
fun smoothingSplineGcv(x: DoubleArray, y: DoubleArray, w: DoubleArray): Smoothing =
    JavaInterp.smoothingSplineGcv(x, y, w)

/**
 * The B-spline basis functions of degree k that are not 0 at x.
 *
 * @param t the knots
 * @param k the degree, 0 to 7
 * @param x the point
 * @return the values and the span
 */
fun bsplineBasis(t: FloatArray, k: Int, x: Float): BasisF32 =
    JavaInterp.bsplineBasis(t, k, x)

/**
 * The basis functions and their derivatives of orders 0 to order.
 *
 * @param t the knots
 * @param k the degree, 0 to 7
 * @param x the point
 * @param order the highest derivative order
 * @return the values (row r holds the derivative of order r) and the span
 */
fun bsplineBasisDerivs(t: FloatArray, k: Int, x: Float, order: Int): BasisF32 =
    JavaInterp.bsplineBasisDerivs(t, k, x, order)

/**
 * The value of a B-spline at x.
 *
 * @param t the knots
 * @param c the coefficients
 * @param k the degree, 0 to 7
 * @param x the point
 * @return the value
 */
fun bsplineValue(t: FloatArray, c: FloatArray, k: Int, x: Float): Double =
    JavaInterp.bsplineValue(t, c, k, x)

/**
 * The derivative of a B-spline at x.
 *
 * @param t the knots
 * @param c the coefficients
 * @param k the degree, 0 to 7
 * @param x the point
 * @param order the derivative order
 * @param ext what to do outside the knots
 * @return the derivative
 */
fun bsplineDerivative(
    t: FloatArray,
    c: FloatArray,
    k: Int,
    x: Float,
    order: Int,
    ext: Extrapolate = Extrapolate.ERROR,
): Double =
    JavaInterp.bsplineDerivative(t, c, k, x, order, ext)

/**
 * The integral of a B-spline from a to b.
 *
 * @param t the knots
 * @param c the coefficients
 * @param k the degree, 0 to 7
 * @param a the start
 * @param b the end
 * @return the integral
 */
fun bsplineIntegral(t: FloatArray, c: FloatArray, k: Int, a: Float, b: Float): Double =
    JavaInterp.bsplineIntegral(t, c, k, a, b)

/**
 * Insert the knot x without a change of the curve.
 *
 * @param t the knots
 * @param c the coefficients
 * @param k the degree, 0 to 7
 * @param x the new knot
 * @return the new knots and coefficients
 */
fun bsplineInsertKnot(t: FloatArray, c: FloatArray, k: Int, x: Float): KnotsF32 =
    JavaInterp.bsplineInsertKnot(t, c, k, x)

/**
 * The coefficients of the B-spline with the given knots that passes through the points.
 *
 * @param t the knots
 * @param x the points
 * @param y the values
 * @param k the degree, 0 to 7
 * @return the coefficients
 */
fun bsplineInterpolateKnots(t: FloatArray, x: FloatArray, y: FloatArray, k: Int): FloatArray =
    JavaInterp.bsplineInterpolateKnots(t, x, y, k)

/**
 * Interpolate the points with a B-spline of degree k and not-a-knot ends.
 *
 * @param x the points, increasing
 * @param y the values
 * @param k the degree, 0 to 7
 * @return the knots and coefficients
 */
fun bsplineInterpolate(x: FloatArray, y: FloatArray, k: Int): KnotsF32 =
    JavaInterp.bsplineInterpolate(x, y, k)

/**
 * Interpolate the points with a B-spline and an end condition.
 *
 * @param x the points, increasing
 * @param y the values
 * @param k the degree, 0 to 7
 * @param end the end condition
 * @param left for CLAMPED: (k-1)/2 end derivatives at the left; else empty
 * @param right for CLAMPED: (k-1)/2 end derivatives at the right; else empty
 * @return the knots and coefficients
 */
fun bsplineInterpolateEnd(
    x: FloatArray,
    y: FloatArray,
    k: Int,
    end: BsplineEnd = BsplineEnd.NOT_A_KNOT,
    left: FloatArray,
    right: FloatArray,
): KnotsF32 =
    JavaInterp.bsplineInterpolateEnd(x, y, k, end, left, right)

/**
 * The least-squares B-spline with the given knots for the points.
 *
 * @param t the knots
 * @param x the points
 * @param y the values
 * @param k the degree, 0 to 7
 * @return the coefficients
 */
fun bsplineLeastSquares(t: FloatArray, x: FloatArray, y: FloatArray, k: Int): FloatArray =
    JavaInterp.bsplineLeastSquares(t, x, y, k)

/**
 * A natural cubic smoothing spline with the smoothing parameter lambda.
 *
 * @param x the points, strictly increasing, at least 3
 * @param y the values
 * @param w the weights above 0, or null for unit weights
 * @param lambda the smoothing parameter, 0 or more
 * @return the fitted values, the slopes, lambda, the effective degrees of freedom and the squared error
 */
fun smoothingSplineLambda(
    x: FloatArray,
    y: FloatArray,
    w: FloatArray,
    lambda: Float,
): SmoothingF32 =
    JavaInterp.smoothingSplineLambda(x, y, w, lambda)

/**
 * A natural cubic smoothing spline with a given weighted squared error.
 *
 * @param x the points, strictly increasing, at least 3
 * @param y the values
 * @param w the weights above 0, or null for unit weights
 * @param target the weighted squared error to reach
 * @return the fitted values, the slopes, lambda, the effective degrees of freedom and the squared error
 */
fun smoothingSplineSse(x: FloatArray, y: FloatArray, w: FloatArray, target: Float): SmoothingF32 =
    JavaInterp.smoothingSplineSse(x, y, w, target)

/**
 * A natural cubic smoothing spline with lambda chosen by generalized cross-validation.
 *
 * @param x the points, strictly increasing, at least 3
 * @param y the values
 * @param w the weights above 0, or null for unit weights
 * @return the fitted values, the slopes, lambda, the effective degrees of freedom and the squared error
 */
fun smoothingSplineGcv(x: FloatArray, y: FloatArray, w: FloatArray): SmoothingF32 =
    JavaInterp.smoothingSplineGcv(x, y, w)

/**
 * Weights of the derivative of order derivative_order at x0 for the nodes: out has n_nodes values.
 *
 * @param x0 a number
 * @param nodes an array of numbers
 * @param derivativeOrder a count or order
 * @return the table of numbers
 */
fun fdWeights(x0: Double, nodes: DoubleArray, derivativeOrder: Int): DoubleArray =
    JavaInterp.fdWeights(x0, nodes, derivativeOrder)

/**
 * Weights of all orders 0..=max_order: out has (max_order+1)*n_nodes values, row m for order m.
 *
 * @param x0 a number
 * @param nodes an array of numbers
 * @param maxOrder a count or order
 * @return the table of numbers
 */
fun fdWeightsAllOrders(x0: Double, nodes: DoubleArray, maxOrder: Int): DoubleArray =
    JavaInterp.fdWeightsAllOrders(x0, nodes, maxOrder)

/**
 * Weights of a standard stencil on spacing 1 (kind 0 central, 1 forward, 2 backward); *count gets the number of points.
 *
 * @param derivativeOrder a count or order
 * @param accuracyOrder a count or order
 * @param kind the kind: 0 central, 1 forward, 2 backward
 * @return the weights, one for each point
 */
fun fdStencilUniform(derivativeOrder: Int, accuracyOrder: Int, kind: Int): DoubleArray =
    JavaInterp.fdStencilUniform(derivativeOrder, accuracyOrder, kind)

/**
 * Derivative of sampled data at every sample: out has n_x values.
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param derivativeOrder a count or order
 * @param points a count or order
 * @return the table of numbers
 */
fun derivativeSampled(
    x: DoubleArray,
    y: DoubleArray,
    derivativeOrder: Int,
    points: Int,
): DoubleArray =
    JavaInterp.derivativeSampled(x, y, derivativeOrder, points)

/**
 * Derivative of sampled data at xq (inside the data); out: 1 value.
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param xq a number
 * @param derivativeOrder a count or order
 * @param points a count or order
 * @return the number
 */
fun derivativeAt(
    x: DoubleArray,
    y: DoubleArray,
    xq: Double,
    derivativeOrder: Int,
    points: Int,
): Double =
    JavaInterp.derivativeAt(x, y, xq, derivativeOrder, points)

/**
 * Derivative and its uncertainty at every sample: out and out_u have n_x values.
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param uY an array of numbers
 * @param derivativeOrder a count or order
 * @param points a count or order
 * @return the values and their uncertainties, two arrays
 */
fun derivativeSampledU(
    x: DoubleArray,
    y: DoubleArray,
    uY: DoubleArray,
    derivativeOrder: Int,
    points: Int,
): Array<DoubleArray> =
    JavaInterp.derivativeSampledU(x, y, uY, derivativeOrder, points)

/**
 * Derivative and its uncertainty at xq; out: 2 values (value, uncertainty).
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param uY an array of numbers
 * @param xq a number
 * @param derivativeOrder a count or order
 * @param points a count or order
 * @return the value, its uncertainty and the rule switch
 */
fun derivativeAtU(
    x: DoubleArray,
    y: DoubleArray,
    uY: DoubleArray,
    xq: Double,
    derivativeOrder: Int,
    points: Int,
): UncertainValue =
    JavaInterp.derivativeAtU(x, y, uY, xq, derivativeOrder, points)

/**
 * Noise gain sqrt(sum w^2) of a weight table; out: 1 value.
 *
 * @param weights an array of numbers
 * @return the number
 */
fun noiseGain(weights: DoubleArray): Double =
    JavaInterp.noiseGain(weights)

/**
 * Weights of the table values for linear interpolation at xq: out has n_x values.
 *
 * @param x an array of numbers
 * @param xq a number
 * @return the table of numbers
 */
fun influenceWeightsLinear(x: DoubleArray, xq: Double): DoubleArray =
    JavaInterp.influenceWeightsLinear(x, xq)

/**
 * Weights of the table values for the cubic spline at xq: out has n_x values; work needs 3*n_x.
 *
 * @param x an array of numbers
 * @param end the end condition
 * @param xq a number
 * @return the table of numbers
 */
fun influenceWeightsCubic(x: DoubleArray, end: End = End.notAKnot(), xq: Double): DoubleArray =
    JavaInterp.influenceWeightsCubic(x, end, xq)

/**
 * Linear interpolation with uncertainty from independent u_y; out: 2 values (value, uncertainty).
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param uY an array of numbers
 * @param xq a number
 * @return the value, its uncertainty and the rule switch
 */
fun linearU(x: DoubleArray, y: DoubleArray, uY: DoubleArray, xq: Double): UncertainValue =
    JavaInterp.linearU(x, y, uY, xq)

/**
 * Linear interpolation with uncertainty from a covariance matrix (n_x*n_x, row-major); out: 2 values.
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param cov an array of numbers
 * @param xq a number
 * @return the value, its uncertainty and the rule switch
 */
fun linearUCov(x: DoubleArray, y: DoubleArray, cov: DoubleArray, xq: Double): UncertainValue =
    JavaInterp.linearUCov(x, y, cov, xq)

/**
 * Linear interpolation with uncertainty of the table and of xq; out: 2 values.
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param uY an array of numbers
 * @param xq a number
 * @param uXq a number
 * @return the value, its uncertainty and the rule switch
 */
fun linearUXq(
    x: DoubleArray,
    y: DoubleArray,
    uY: DoubleArray,
    xq: Double,
    uXq: Double,
): UncertainValue =
    JavaInterp.linearUXq(x, y, uY, xq, uXq)

/**
 * Covariance of the linear values at xq1 and xq2; out: 1 value.
 *
 * @param x an array of numbers
 * @param uY an array of numbers
 * @param xq1 a number
 * @param xq2 a number
 * @return the number
 */
fun covarianceBetweenLinear(x: DoubleArray, uY: DoubleArray, xq1: Double, xq2: Double): Double =
    JavaInterp.covarianceBetweenLinear(x, uY, xq1, xq2)

/**
 * Cubic spline value with uncertainty; work needs 4*n_x; out: 2 values.
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param uY an array of numbers
 * @param end the end condition
 * @param xq a number
 * @return the value, its uncertainty and the rule switch
 */
fun cubicU(
    x: DoubleArray,
    y: DoubleArray,
    uY: DoubleArray,
    end: End = End.notAKnot(),
    xq: Double,
): UncertainValue =
    JavaInterp.cubicU(x, y, uY, end, xq)

/**
 * Cubic spline value with uncertainty from a covariance matrix (n_x*n_x); work needs 4*n_x; out: 2 values.
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param cov an array of numbers
 * @param end the end condition
 * @param xq a number
 * @return the value, its uncertainty and the rule switch
 */
fun cubicUCov(
    x: DoubleArray,
    y: DoubleArray,
    cov: DoubleArray,
    end: End = End.notAKnot(),
    xq: Double,
): UncertainValue =
    JavaInterp.cubicUCov(x, y, cov, end, xq)

/**
 * Cubic spline value with uncertainty of the table and of xq; work needs 4*n_x; out: 2 values.
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param uY an array of numbers
 * @param end the end condition
 * @param xq a number
 * @param uXq a number
 * @return the value, its uncertainty and the rule switch
 */
fun cubicUXq(
    x: DoubleArray,
    y: DoubleArray,
    uY: DoubleArray,
    end: End = End.notAKnot(),
    xq: Double,
    uXq: Double,
): UncertainValue =
    JavaInterp.cubicUXq(x, y, uY, end, xq, uXq)

/**
 * Covariance of the cubic spline values at xq1 and xq2; work needs 5*n_x; out: 1 value.
 *
 * @param x an array of numbers
 * @param uY an array of numbers
 * @param end the end condition
 * @param xq1 a number
 * @param xq2 a number
 * @return the number
 */
fun covarianceBetweenCubic(
    x: DoubleArray,
    uY: DoubleArray,
    end: End = End.notAKnot(),
    xq1: Double,
    xq2: Double,
): Double =
    JavaInterp.covarianceBetweenCubic(x, uY, end, xq1, xq2)

/**
 * PCHIP value with uncertainty; work needs 3*n_x; out: 2 values; *rule_switch is 1 when the slope rule switches.
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param uY an array of numbers
 * @param xq a number
 * @return the value, its uncertainty and the rule switch
 */
fun pchipU(x: DoubleArray, y: DoubleArray, uY: DoubleArray, xq: Double): UncertainValue =
    JavaInterp.pchipU(x, y, uY, xq)

/**
 * PCHIP value with uncertainty of the table and of xq; out: 2 values; *rule_switch as for pchip_u.
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param uY an array of numbers
 * @param xq a number
 * @param uXq a number
 * @return the value, its uncertainty and the rule switch
 */
fun pchipUXq(
    x: DoubleArray,
    y: DoubleArray,
    uY: DoubleArray,
    xq: Double,
    uXq: Double,
): UncertainValue =
    JavaInterp.pchipUXq(x, y, uY, xq, uXq)

/**
 * Akima value with uncertainty; work needs 3*n_x; out: 2 values; *rule_switch is 1 when the slope rule switches.
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param uY an array of numbers
 * @param xq a number
 * @return the value, its uncertainty and the rule switch
 */
fun akimaU(x: DoubleArray, y: DoubleArray, uY: DoubleArray, xq: Double): UncertainValue =
    JavaInterp.akimaU(x, y, uY, xq)

/**
 * Akima value with uncertainty of the table and of xq; out: 2 values; *rule_switch as for akima_u.
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param uY an array of numbers
 * @param xq a number
 * @param uXq a number
 * @return the value, its uncertainty and the rule switch
 */
fun akimaUXq(
    x: DoubleArray,
    y: DoubleArray,
    uY: DoubleArray,
    xq: Double,
    uXq: Double,
): UncertainValue =
    JavaInterp.akimaUXq(x, y, uY, xq, uXq)

/**
 * Weights of the derivative of order derivative_order at x0 for the nodes: out has n_nodes values.
 *
 * @param x0 a number
 * @param nodes an array of numbers
 * @param derivativeOrder a count or order
 * @return the table of numbers
 */
fun fdWeights(x0: Float, nodes: FloatArray, derivativeOrder: Int): FloatArray =
    JavaInterp.fdWeights(x0, nodes, derivativeOrder)

/**
 * Weights of all orders 0..=max_order: out has (max_order+1)*n_nodes values, row m for order m.
 *
 * @param x0 a number
 * @param nodes an array of numbers
 * @param maxOrder a count or order
 * @return the table of numbers
 */
fun fdWeightsAllOrders(x0: Float, nodes: FloatArray, maxOrder: Int): FloatArray =
    JavaInterp.fdWeightsAllOrders(x0, nodes, maxOrder)

/**
 * Derivative of sampled data at every sample: out has n_x values.
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param derivativeOrder a count or order
 * @param points a count or order
 * @return the table of numbers
 */
fun derivativeSampled(
    x: FloatArray,
    y: FloatArray,
    derivativeOrder: Int,
    points: Int,
): FloatArray =
    JavaInterp.derivativeSampled(x, y, derivativeOrder, points)

/**
 * Derivative of sampled data at xq (inside the data); out: 1 value.
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param xq a number
 * @param derivativeOrder a count or order
 * @param points a count or order
 * @return the number
 */
fun derivativeAt(
    x: FloatArray,
    y: FloatArray,
    xq: Float,
    derivativeOrder: Int,
    points: Int,
): Float =
    JavaInterp.derivativeAt(x, y, xq, derivativeOrder, points)

/**
 * Derivative and its uncertainty at every sample: out and out_u have n_x values.
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param uY an array of numbers
 * @param derivativeOrder a count or order
 * @param points a count or order
 * @return the values and their uncertainties, two arrays
 */
fun derivativeSampledU(
    x: FloatArray,
    y: FloatArray,
    uY: FloatArray,
    derivativeOrder: Int,
    points: Int,
): Array<FloatArray> =
    JavaInterp.derivativeSampledU(x, y, uY, derivativeOrder, points)

/**
 * Derivative and its uncertainty at xq; out: 2 values (value, uncertainty).
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param uY an array of numbers
 * @param xq a number
 * @param derivativeOrder a count or order
 * @param points a count or order
 * @return the value, its uncertainty and the rule switch
 */
fun derivativeAtU(
    x: FloatArray,
    y: FloatArray,
    uY: FloatArray,
    xq: Float,
    derivativeOrder: Int,
    points: Int,
): UncertainValue =
    JavaInterp.derivativeAtU(x, y, uY, xq, derivativeOrder, points)

/**
 * Noise gain sqrt(sum w^2) of a weight table; out: 1 value.
 *
 * @param weights an array of numbers
 * @return the number
 */
fun noiseGain(weights: FloatArray): Float =
    JavaInterp.noiseGain(weights)

/**
 * Weights of the table values for linear interpolation at xq: out has n_x values.
 *
 * @param x an array of numbers
 * @param xq a number
 * @return the table of numbers
 */
fun influenceWeightsLinear(x: FloatArray, xq: Float): FloatArray =
    JavaInterp.influenceWeightsLinear(x, xq)

/**
 * Weights of the table values for the cubic spline at xq: out has n_x values; work needs 3*n_x.
 *
 * @param x an array of numbers
 * @param end the end condition
 * @param xq a number
 * @return the table of numbers
 */
fun influenceWeightsCubic(x: FloatArray, end: End = End.notAKnot(), xq: Float): FloatArray =
    JavaInterp.influenceWeightsCubic(x, end, xq)

/**
 * Linear interpolation with uncertainty from independent u_y; out: 2 values (value, uncertainty).
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param uY an array of numbers
 * @param xq a number
 * @return the value, its uncertainty and the rule switch
 */
fun linearU(x: FloatArray, y: FloatArray, uY: FloatArray, xq: Float): UncertainValue =
    JavaInterp.linearU(x, y, uY, xq)

/**
 * Linear interpolation with uncertainty from a covariance matrix (n_x*n_x, row-major); out: 2 values.
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param cov an array of numbers
 * @param xq a number
 * @return the value, its uncertainty and the rule switch
 */
fun linearUCov(x: FloatArray, y: FloatArray, cov: FloatArray, xq: Float): UncertainValue =
    JavaInterp.linearUCov(x, y, cov, xq)

/**
 * Linear interpolation with uncertainty of the table and of xq; out: 2 values.
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param uY an array of numbers
 * @param xq a number
 * @param uXq a number
 * @return the value, its uncertainty and the rule switch
 */
fun linearUXq(
    x: FloatArray,
    y: FloatArray,
    uY: FloatArray,
    xq: Float,
    uXq: Float,
): UncertainValue =
    JavaInterp.linearUXq(x, y, uY, xq, uXq)

/**
 * Covariance of the linear values at xq1 and xq2; out: 1 value.
 *
 * @param x an array of numbers
 * @param uY an array of numbers
 * @param xq1 a number
 * @param xq2 a number
 * @return the number
 */
fun covarianceBetweenLinear(x: FloatArray, uY: FloatArray, xq1: Float, xq2: Float): Float =
    JavaInterp.covarianceBetweenLinear(x, uY, xq1, xq2)

/**
 * Cubic spline value with uncertainty; work needs 4*n_x; out: 2 values.
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param uY an array of numbers
 * @param end the end condition
 * @param xq a number
 * @return the value, its uncertainty and the rule switch
 */
fun cubicU(
    x: FloatArray,
    y: FloatArray,
    uY: FloatArray,
    end: End = End.notAKnot(),
    xq: Float,
): UncertainValue =
    JavaInterp.cubicU(x, y, uY, end, xq)

/**
 * Cubic spline value with uncertainty from a covariance matrix (n_x*n_x); work needs 4*n_x; out: 2 values.
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param cov an array of numbers
 * @param end the end condition
 * @param xq a number
 * @return the value, its uncertainty and the rule switch
 */
fun cubicUCov(
    x: FloatArray,
    y: FloatArray,
    cov: FloatArray,
    end: End = End.notAKnot(),
    xq: Float,
): UncertainValue =
    JavaInterp.cubicUCov(x, y, cov, end, xq)

/**
 * Cubic spline value with uncertainty of the table and of xq; work needs 4*n_x; out: 2 values.
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param uY an array of numbers
 * @param end the end condition
 * @param xq a number
 * @param uXq a number
 * @return the value, its uncertainty and the rule switch
 */
fun cubicUXq(
    x: FloatArray,
    y: FloatArray,
    uY: FloatArray,
    end: End = End.notAKnot(),
    xq: Float,
    uXq: Float,
): UncertainValue =
    JavaInterp.cubicUXq(x, y, uY, end, xq, uXq)

/**
 * Covariance of the cubic spline values at xq1 and xq2; work needs 5*n_x; out: 1 value.
 *
 * @param x an array of numbers
 * @param uY an array of numbers
 * @param end the end condition
 * @param xq1 a number
 * @param xq2 a number
 * @return the number
 */
fun covarianceBetweenCubic(
    x: FloatArray,
    uY: FloatArray,
    end: End = End.notAKnot(),
    xq1: Float,
    xq2: Float,
): Float =
    JavaInterp.covarianceBetweenCubic(x, uY, end, xq1, xq2)

/**
 * PCHIP value with uncertainty; work needs 3*n_x; out: 2 values; *rule_switch is 1 when the slope rule switches.
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param uY an array of numbers
 * @param xq a number
 * @return the value, its uncertainty and the rule switch
 */
fun pchipU(x: FloatArray, y: FloatArray, uY: FloatArray, xq: Float): UncertainValue =
    JavaInterp.pchipU(x, y, uY, xq)

/**
 * PCHIP value with uncertainty of the table and of xq; out: 2 values; *rule_switch as for pchip_u.
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param uY an array of numbers
 * @param xq a number
 * @param uXq a number
 * @return the value, its uncertainty and the rule switch
 */
fun pchipUXq(
    x: FloatArray,
    y: FloatArray,
    uY: FloatArray,
    xq: Float,
    uXq: Float,
): UncertainValue =
    JavaInterp.pchipUXq(x, y, uY, xq, uXq)

/**
 * Akima value with uncertainty; work needs 3*n_x; out: 2 values; *rule_switch is 1 when the slope rule switches.
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param uY an array of numbers
 * @param xq a number
 * @return the value, its uncertainty and the rule switch
 */
fun akimaU(x: FloatArray, y: FloatArray, uY: FloatArray, xq: Float): UncertainValue =
    JavaInterp.akimaU(x, y, uY, xq)

/**
 * Akima value with uncertainty of the table and of xq; out: 2 values; *rule_switch as for akima_u.
 *
 * @param x an array of numbers
 * @param y an array of numbers
 * @param uY an array of numbers
 * @param xq a number
 * @param uXq a number
 * @return the value, its uncertainty and the rule switch
 */
fun akimaUXq(
    x: FloatArray,
    y: FloatArray,
    uY: FloatArray,
    xq: Float,
    uXq: Float,
): UncertainValue =
    JavaInterp.akimaUXq(x, y, uY, xq, uXq)

/**
 * Floater-Hormann weights of blending degree d for the nodes x.
 *
 * @param x the nodes, strictly increasing
 * @param d the blending degree, 0 to x.length - 1
 * @return the weights, as many as x
 */
fun floaterHormannWeights(x: DoubleArray, d: Int): DoubleArray =
    JavaInterp.floaterHormannWeights(x, d)

/**
 * The value of the rational interpolant with weights w at t.
 *
 * @param x the nodes
 * @param y the values at the nodes
 * @param w the weights of floaterHormannWeights
 * @param t the point
 * @param ext what to do outside the nodes
 * @return the value
 */
fun barycentricRationalEval(
    x: DoubleArray,
    y: DoubleArray,
    w: DoubleArray,
    t: Double,
    ext: Extrapolate = Extrapolate.ERROR,
): Double =
    JavaInterp.barycentricRationalEval(x, y, w, t, ext)

/**
 * The first derivative of the rational interpolant with weights w at t.
 *
 * @param x the nodes
 * @param y the values at the nodes
 * @param w the weights of floaterHormannWeights
 * @param t the point
 * @param ext what to do outside the nodes
 * @return the derivative
 */
fun barycentricRationalDerivative(
    x: DoubleArray,
    y: DoubleArray,
    w: DoubleArray,
    t: Double,
    ext: Extrapolate = Extrapolate.ERROR,
): Double =
    JavaInterp.barycentricRationalDerivative(x, y, w, t, ext)

/**
 * The Floater-Hormann interpolant at t (weights and value in one call).
 *
 * @param x the nodes, strictly increasing
 * @param y the values at the nodes
 * @param d the blending degree, 0 to x.length - 1
 * @param t the point
 * @param ext what to do outside the nodes
 * @return the value
 */
fun floaterHormann(
    x: DoubleArray,
    y: DoubleArray,
    d: Int,
    t: Double,
    ext: Extrapolate = Extrapolate.ERROR,
): Double =
    JavaInterp.floaterHormann(x, y, d, t, ext)

/**
 * Floater-Hormann weights of blending degree d for the nodes x.
 *
 * @param x the nodes, strictly increasing
 * @param d the blending degree, 0 to x.length - 1
 * @return the weights, as many as x
 */
fun floaterHormannWeights(x: FloatArray, d: Int): FloatArray =
    JavaInterp.floaterHormannWeights(x, d)

/**
 * The value of the rational interpolant with weights w at t.
 *
 * @param x the nodes
 * @param y the values at the nodes
 * @param w the weights of floaterHormannWeights
 * @param t the point
 * @param ext what to do outside the nodes
 * @return the value
 */
fun barycentricRationalEval(
    x: FloatArray,
    y: FloatArray,
    w: FloatArray,
    t: Float,
    ext: Extrapolate = Extrapolate.ERROR,
): Double =
    JavaInterp.barycentricRationalEval(x, y, w, t, ext)

/**
 * The first derivative of the rational interpolant with weights w at t.
 *
 * @param x the nodes
 * @param y the values at the nodes
 * @param w the weights of floaterHormannWeights
 * @param t the point
 * @param ext what to do outside the nodes
 * @return the derivative
 */
fun barycentricRationalDerivative(
    x: FloatArray,
    y: FloatArray,
    w: FloatArray,
    t: Float,
    ext: Extrapolate = Extrapolate.ERROR,
): Double =
    JavaInterp.barycentricRationalDerivative(x, y, w, t, ext)

/**
 * The Floater-Hormann interpolant at t (weights and value in one call).
 *
 * @param x the nodes, strictly increasing
 * @param y the values at the nodes
 * @param d the blending degree, 0 to x.length - 1
 * @param t the point
 * @param ext what to do outside the nodes
 * @return the value
 */
fun floaterHormann(
    x: FloatArray,
    y: FloatArray,
    d: Int,
    t: Float,
    ext: Extrapolate = Extrapolate.ERROR,
): Double =
    JavaInterp.floaterHormann(x, y, d, t, ext)

/**
 * The multilinear value at p on a grid of 1 to 8 axes.
 *
 * @param axes one array of rising knots for each axis
 * @param z the values, last axis fastest
 * @param p the point, one coordinate for each axis
 * @param outside what to do outside the grid
 * @return the value
 */
fun linearNd(
    axes: Array<DoubleArray>,
    z: DoubleArray,
    p: DoubleArray,
    outside: Outside = Outside.ERROR,
): Double =
    JavaInterp.linearNd(axes, z, p, outside)

/**
 * The multilinear value at p and the partial derivative along each axis.
 *
 * @param axes one array of rising knots for each axis
 * @param z the values, last axis fastest
 * @param p the point, one coordinate for each axis
 * @param outside what to do outside the grid
 * @return the value and the gradient
 */
fun linearNdGrad(
    axes: Array<DoubleArray>,
    z: DoubleArray,
    p: DoubleArray,
    outside: Outside = Outside.ERROR,
): Gradient =
    JavaInterp.linearNdGrad(axes, z, p, outside)

/**
 * The value of the nearest grid knot.
 *
 * @param axes one array of rising knots for each axis
 * @param z the values, last axis fastest
 * @param p the point, one coordinate for each axis
 * @param outside what to do outside the grid
 * @return the value
 */
fun nearestNd(
    axes: Array<DoubleArray>,
    z: DoubleArray,
    p: DoubleArray,
    outside: Outside = Outside.ERROR,
): Double =
    JavaInterp.nearestNd(axes, z, p, outside)

/**
 * The trilinear value and partials at p.
 *
 * @param x the knots of the first axis
 * @param y the knots of the second axis
 * @param w the knots of the third axis
 * @param z the values, z[(i * ny + j) * nw + k]
 * @param p the point, 3 values
 * @param outside what to do outside the grid
 * @return value, d/dx, d/dy, d/dw
 */
fun linear3(
    x: DoubleArray,
    y: DoubleArray,
    w: DoubleArray,
    z: DoubleArray,
    p: DoubleArray,
    outside: Outside = Outside.ERROR,
): DoubleArray =
    JavaInterp.linear3(x, y, w, z, p, outside)

/**
 * The slopes that the tricubic method needs: 7 blocks of nx * ny * nw values.
 *
 * @param x the knots of the first axis
 * @param y the knots of the second axis
 * @param w the knots of the third axis
 * @param z the values, z[(i * ny + j) * nw + k]
 * @return the slopes
 */
fun tricubicSlopes(x: DoubleArray, y: DoubleArray, w: DoubleArray, z: DoubleArray): DoubleArray =
    JavaInterp.tricubicSlopes(x, y, w, z)

/**
 * The tricubic value and partials at p.
 *
 * @param x the knots of the first axis
 * @param y the knots of the second axis
 * @param w the knots of the third axis
 * @param z the values, z[(i * ny + j) * nw + k]
 * @param slopes the result of tricubicSlopes
 * @param p the point, 3 values
 * @param outside what to do outside the grid
 * @return value, d/dx, d/dy, d/dw
 */
fun tricubic(
    x: DoubleArray,
    y: DoubleArray,
    w: DoubleArray,
    z: DoubleArray,
    slopes: DoubleArray,
    p: DoubleArray,
    outside: Outside = Outside.ERROR,
): DoubleArray =
    JavaInterp.tricubic(x, y, w, z, slopes, p, outside)

/**
 * Fit a radial basis function surface through scattered points.
 *
 * @param kernel the kernel
 * @param dim the number of coordinates, 1 to 3
 * @param pts the points one after the other, n * dim values
 * @param y the n values
 * @param shape the width of the Gaussian and multiquadric kernels
 * @param smoothing 0 for a surface through every point
 * @return the weights, the tail and the condition estimate
 */
fun rbfFit(
    kernel: RbfKernel,
    dim: Int,
    pts: DoubleArray,
    y: DoubleArray,
    shape: Double,
    smoothing: Double,
): RbfFit =
    JavaInterp.rbfFit(kernel, dim, pts, y, shape, smoothing)

/**
 * The value of a fitted radial basis function surface.
 *
 * @param kernel the kernel of the fit
 * @param dim the number of coordinates, 1 to 3
 * @param pts the points of the fit
 * @param coef the coefficients of the fit
 * @param shape the shape of the fit
 * @param p the point, dim values
 * @return the value
 */
fun rbfValue(
    kernel: RbfKernel,
    dim: Int,
    pts: DoubleArray,
    coef: DoubleArray,
    shape: Double,
    p: DoubleArray,
): Double =
    JavaInterp.rbfValue(kernel, dim, pts, coef, shape, p)

/**
 * The inverse-distance-weighted value at p.
 *
 * @param dim the number of coordinates, 1 to 3
 * @param pts the points one after the other, n * dim values
 * @param y the n values
 * @param power 1 or more
 * @param p the point, dim values
 * @return the value
 */
fun idwValue(dim: Int, pts: DoubleArray, y: DoubleArray, power: Int, p: DoubleArray): Double =
    JavaInterp.idwValue(dim, pts, y, power, p)

/**
 * The multilinear value at p on a grid of 1 to 8 axes.
 *
 * @param axes one array of rising knots for each axis
 * @param z the values, last axis fastest
 * @param p the point, one coordinate for each axis
 * @param outside what to do outside the grid
 * @return the value
 */
fun linearNd(
    axes: Array<FloatArray>,
    z: FloatArray,
    p: FloatArray,
    outside: Outside = Outside.ERROR,
): Double =
    JavaInterp.linearNd(axes, z, p, outside)

/**
 * The multilinear value at p and the partial derivative along each axis.
 *
 * @param axes one array of rising knots for each axis
 * @param z the values, last axis fastest
 * @param p the point, one coordinate for each axis
 * @param outside what to do outside the grid
 * @return the value and the gradient
 */
fun linearNdGrad(
    axes: Array<FloatArray>,
    z: FloatArray,
    p: FloatArray,
    outside: Outside = Outside.ERROR,
): GradientF32 =
    JavaInterp.linearNdGrad(axes, z, p, outside)

/**
 * The value of the nearest grid knot.
 *
 * @param axes one array of rising knots for each axis
 * @param z the values, last axis fastest
 * @param p the point, one coordinate for each axis
 * @param outside what to do outside the grid
 * @return the value
 */
fun nearestNd(
    axes: Array<FloatArray>,
    z: FloatArray,
    p: FloatArray,
    outside: Outside = Outside.ERROR,
): Double =
    JavaInterp.nearestNd(axes, z, p, outside)

/**
 * The trilinear value and partials at p.
 *
 * @param x the knots of the first axis
 * @param y the knots of the second axis
 * @param w the knots of the third axis
 * @param z the values, z[(i * ny + j) * nw + k]
 * @param p the point, 3 values
 * @param outside what to do outside the grid
 * @return value, d/dx, d/dy, d/dw
 */
fun linear3(
    x: FloatArray,
    y: FloatArray,
    w: FloatArray,
    z: FloatArray,
    p: FloatArray,
    outside: Outside = Outside.ERROR,
): FloatArray =
    JavaInterp.linear3(x, y, w, z, p, outside)

/**
 * The slopes that the tricubic method needs: 7 blocks of nx * ny * nw values.
 *
 * @param x the knots of the first axis
 * @param y the knots of the second axis
 * @param w the knots of the third axis
 * @param z the values, z[(i * ny + j) * nw + k]
 * @return the slopes
 */
fun tricubicSlopes(x: FloatArray, y: FloatArray, w: FloatArray, z: FloatArray): FloatArray =
    JavaInterp.tricubicSlopes(x, y, w, z)

/**
 * The tricubic value and partials at p.
 *
 * @param x the knots of the first axis
 * @param y the knots of the second axis
 * @param w the knots of the third axis
 * @param z the values, z[(i * ny + j) * nw + k]
 * @param slopes the result of tricubicSlopes
 * @param p the point, 3 values
 * @param outside what to do outside the grid
 * @return value, d/dx, d/dy, d/dw
 */
fun tricubic(
    x: FloatArray,
    y: FloatArray,
    w: FloatArray,
    z: FloatArray,
    slopes: FloatArray,
    p: FloatArray,
    outside: Outside = Outside.ERROR,
): FloatArray =
    JavaInterp.tricubic(x, y, w, z, slopes, p, outside)

/**
 * Fit a radial basis function surface through scattered points.
 *
 * @param kernel the kernel
 * @param dim the number of coordinates, 1 to 3
 * @param pts the points one after the other, n * dim values
 * @param y the n values
 * @param shape the width of the Gaussian and multiquadric kernels
 * @param smoothing 0 for a surface through every point
 * @return the weights, the tail and the condition estimate
 */
fun rbfFit(
    kernel: RbfKernel,
    dim: Int,
    pts: FloatArray,
    y: FloatArray,
    shape: Double,
    smoothing: Double,
): RbfFitF32 =
    JavaInterp.rbfFit(kernel, dim, pts, y, shape, smoothing)

/**
 * The value of a fitted radial basis function surface.
 *
 * @param kernel the kernel of the fit
 * @param dim the number of coordinates, 1 to 3
 * @param pts the points of the fit
 * @param coef the coefficients of the fit
 * @param shape the shape of the fit
 * @param p the point, dim values
 * @return the value
 */
fun rbfValue(
    kernel: RbfKernel,
    dim: Int,
    pts: FloatArray,
    coef: FloatArray,
    shape: Double,
    p: FloatArray,
): Double =
    JavaInterp.rbfValue(kernel, dim, pts, coef, shape, p)

/**
 * The inverse-distance-weighted value at p.
 *
 * @param dim the number of coordinates, 1 to 3
 * @param pts the points one after the other, n * dim values
 * @param y the n values
 * @param power 1 or more
 * @param p the point, dim values
 * @return the value
 */
fun idwValue(dim: Int, pts: FloatArray, y: FloatArray, power: Int, p: FloatArray): Double =
    JavaInterp.idwValue(dim, pts, y, power, p)

/**
 * Fit an AAA rational approximation.
 *
 * @param z the sample points, all different
 * @param f the values at the points
 * @param tolerance the relative error to reach
 * @param maxDegree the largest number of support points, 1 to 60
 * @return the support points, their values and the weights, one after the other (3 * m numbers)
 */
fun aaaFit(z: DoubleArray, f: DoubleArray, tolerance: Double, maxDegree: Int): DoubleArray =
    JavaInterp.aaaFit(z, f, tolerance, maxDegree)

/**
 * Evaluate an AAA rational approximation.
 *
 * @param fit the result of aaaFit
 * @param x the point
 * @return the value
 */
fun aaaEval(fit: DoubleArray, x: Double): Double =
    JavaInterp.aaaEval(fit, x)

/**
 * Fit an AAA rational approximation.
 *
 * @param z the sample points, all different
 * @param f the values at the points
 * @param tolerance the relative error to reach
 * @param maxDegree the largest number of support points, 1 to 60
 * @return the support points, their values and the weights, one after the other (3 * m numbers)
 */
fun aaaFit(z: FloatArray, f: FloatArray, tolerance: Double, maxDegree: Int): FloatArray =
    JavaInterp.aaaFit(z, f, tolerance, maxDegree)

/**
 * Evaluate an AAA rational approximation.
 *
 * @param fit the result of aaaFit
 * @param x the point
 * @return the value
 */
fun aaaEval(fit: FloatArray, x: Double): Double =
    JavaInterp.aaaEval(fit, x)
