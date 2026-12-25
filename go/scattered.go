package interp

import (
	"errors"
	"fmt"
	"math"
)

// Interpolation between scattered points in 1, 2 and 3 dimensions: radial basis
// functions (RBF) and inverse-distance weighting (IDW). pts holds n points
// row-major (pts[i*dim+k]); y holds the n values.

// ErrDuplicatePoints indicates that two points are equal.
var ErrDuplicatePoints = errors.New("two points are equal")

// ErrIllConditioned indicates that the RBF system is too badly conditioned.
var ErrIllConditioned = errors.New("the system is ill-conditioned")

// DuplicatePointsError reports two equal points, with both indices.
type DuplicatePointsError struct{ First, Second int }

func (e *DuplicatePointsError) Error() string {
	return fmt.Sprintf("points %d and %d are equal", e.First, e.Second)
}

// Is matches the sentinel for DuplicatePointsError.
func (e *DuplicatePointsError) Is(target error) bool { return target == ErrDuplicatePoints }

// IllConditionedError reports a bad condition number; no result is returned.
// Log10Estimate is the whole part of log10 of the estimate (math.MaxUint32 when
// the estimate is infinite).
type IllConditionedError struct{ Log10Estimate uint32 }

func (e *IllConditionedError) Error() string {
	return fmt.Sprintf("the system is ill-conditioned (condition estimate about 1e%d)", e.Log10Estimate)
}

// Is matches the sentinel for IllConditionedError.
func (e *IllConditionedError) Is(target error) bool { return target == ErrIllConditioned }

// Kernel selects the radial function of an RBF model.
type Kernel int

const (
	// KernelThinPlate is r^2 ln r with a degree 1 tail; shape is not used.
	KernelThinPlate Kernel = iota
	// KernelCubic is r^3 with a degree 1 tail; shape is not used.
	KernelCubic
	// KernelGaussian is exp(-(e r)^2), no tail; shape e > 0.
	KernelGaussian
	// KernelMultiquadric is sqrt(1+(e r)^2) with a constant tail; shape e > 0.
	KernelMultiquadric
)

func log10Floor(v float64) uint32 {
	if math.IsInf(v, 0) || math.IsNaN(v) {
		return math.MaxUint32
	}
	k := uint32(0)
	for v >= 10 {
		v /= 10
		k++
	}
	return k
}

func checkDim(dim int) error {
	if dim < 1 || dim > 3 {
		return &InvalidInputError{"dim", "the dimension must be 1, 2 or 3"}
	}
	return nil
}

// RBFTailLen returns the number of tail terms: constant, then one for each coordinate.
func RBFTailLen(kernel Kernel, dim int) int {
	switch kernel {
	case KernelThinPlate, KernelCubic:
		return dim + 1
	case KernelMultiquadric:
		return 1
	case KernelGaussian:
		return 0
	}
	return 0
}

// RBFCoefLen returns n plus the tail length: the length of coef.
func RBFCoefLen(kernel Kernel, dim, n int) int { return n + RBFTailLen(kernel, dim) }

// RBFWorkLen returns the square of RBFCoefLen: the length of work for RBFFit.
func RBFWorkLen(kernel Kernel, dim, n int) int {
	m := RBFCoefLen(kernel, dim, n)
	return m * m
}

func dist2[T Float](a, b []T) T {
	var acc T
	for i := range a {
		d := a[i] - b[i]
		acc = mulAdd(d, d, acc)
	}
	return acc
}

func phi[T Float](kernel Kernel, r2, shape T) T {
	switch kernel {
	case KernelThinPlate:
		if r2 > 0 {
			return T(T(0.5)*r2) * T(math.Log(float64(r2)))
		}
		return 0
	case KernelCubic:
		return r2 * sqrt(r2)
	case KernelGaussian:
		return T(math.Exp(float64(-T(shape*shape) * r2)))
	case KernelMultiquadric:
		return sqrt(mulAdd(T(shape*shape), r2, 1))
	}
	return 0
}

func basis[T Float](q []T, k int) T {
	if k == 0 {
		return 1
	}
	if k-1 < len(q) {
		return q[k-1]
	}
	return 0
}

func checkPoints[T Float](dim int, pts, y []T) (int, error) {
	if err := checkDim(dim); err != nil {
		return 0, err
	}
	n := len(y)
	if n == 0 {
		return 0, &TooFewPointsError{"y", 0, 1}
	}
	if len(pts) != n*dim {
		return 0, &LengthMismatchError{"pts", n * dim, len(pts)}
	}
	for i, v := range pts {
		if !isFinite(v) {
			return 0, &NotFiniteError{"pts", i}
		}
	}
	for i, v := range y {
		if !isFinite(v) {
			return 0, &NotFiniteError{"y", i}
		}
	}
	return n, nil
}

func checkShape[T Float](kernel Kernel, shape T) error {
	if (kernel == KernelGaussian || kernel == KernelMultiquadric) && (!isFinite(shape) || shape <= 0) {
		return &InvalidInputError{"shape", "must be finite and greater than 0"}
	}
	return nil
}

func maxValue[T Float]() T {
	big := math.MaxFloat64
	if is32[T]() {
		big = math.MaxFloat32
	}
	return T(big)
}

// solve solves a x = rhs in place by Gaussian elimination with row pivoting and
// returns the ratio of the largest to the smallest absolute pivot (infinite
// for a zero pivot).
func solve[T Float](a, rhs []T, nn int) T {
	var big T
	small := maxValue[T]()
	for col := range nn {
		best, bestAbs := col, T(0)
		for r := col; r < nn; r++ {
			if v := abs(a[r*nn+col]); v > bestAbs {
				bestAbs, best = v, r
			}
		}
		if isNaN(bestAbs) || bestAbs <= 0 {
			return T(math.Inf(1))
		}
		if best != col {
			for c := range nn {
				a[col*nn+c], a[best*nn+c] = a[best*nn+c], a[col*nn+c]
			}
			rhs[col], rhs[best] = rhs[best], rhs[col]
		}
		big, small = max(big, bestAbs), min(small, bestAbs)
		pivot := a[col*nn+col]
		for r := col + 1; r < nn; r++ {
			f := a[r*nn+col] / pivot
			for c := col; c < nn; c++ {
				a[r*nn+c] = mulAdd(-f, a[col*nn+c], a[r*nn+c])
			}
			rhs[r] = mulAdd(-f, rhs[col], rhs[r])
		}
	}
	for i := nn - 1; i >= 0; i-- {
		s := rhs[i]
		for c := i + 1; c < nn; c++ {
			s = mulAdd(-a[i*nn+c], rhs[c], s)
		}
		rhs[i] = s / a[i*nn+i]
	}
	return big / small
}

// RBFFit fits an RBF model and fills coef (RBFCoefLen values: the n weights,
// then the tail). It returns the condition number estimate. dim is 1, 2 or 3;
// pts has n*dim finite coordinates, y n finite values. shape (1/length) is used
// by the Gaussian and multiquadric kernels and must be finite and above 0 for
// them. smoothing is finite and 0 or more: 0 gives an interpolant. work has at
// least RBFWorkLen values and is overwritten.
// Errors: InvalidInputError (dim, shape, smoothing, pts), TooFewPointsError,
// LengthMismatchError (pts, coef), NotFiniteError (pts, y),
// BufferTooShortError (work), DuplicatePointsError, IllConditionedError,
// OutOfRangeError (coef).
func RBFFit[T Float](kernel Kernel, dim int, pts, y []T, shape, smoothing T, work, coef []T) (T, error) {
	n, err := checkPoints(dim, pts, y)
	if err != nil {
		return 0, err
	}
	if err := checkShape(kernel, shape); err != nil {
		return 0, err
	}
	if !isFinite(smoothing) || smoothing < 0 {
		return 0, &InvalidInputError{"smoothing", "must be finite and 0 or more"}
	}
	nn := n + RBFTailLen(kernel, dim)
	if len(coef) != nn {
		return 0, &LengthMismatchError{"coef", nn, len(coef)}
	}
	if len(work) < nn*nn {
		return 0, &BufferTooShortError{"work", nn * nn, len(work)}
	}
	if err := checkDuplicates(dim, n, pts); err != nil {
		return 0, err
	}
	a := work[:nn*nn]
	buildMatrix(kernel, dim, n, pts, shape, smoothing, a)
	for i := range coef {
		coef[i] = 0
		if i < n {
			coef[i] = y[i]
		}
	}
	ratio := solve(a, coef, nn)
	if !(isFinite(ratio) && ratio*epsilon[T]() < T(0.01)) {
		return 0, &IllConditionedError{log10Floor(float64(ratio))}
	}
	return ratio, checkRBFCoef(coef)
}

func checkRBFCoef[T Float](coef []T) error {
	for _, c := range coef {
		if !isFinite(c) {
			return &OutOfRangeError{"coef"}
		}
	}
	return nil
}

func checkDuplicates[T Float](dim, n int, pts []T) error {
	for i := range n {
		for k := i + 1; k < n; k++ {
			same := true
			for d := range dim {
				same = same && pts[i*dim+d] == pts[k*dim+d]
			}
			if same {
				return &DuplicatePointsError{i, k}
			}
		}
	}
	return nil
}

// buildMatrix fills the system matrix [A+lambda I, P; P^T, 0].
func buildMatrix[T Float](kernel Kernel, dim, n int, pts []T, shape, smoothing T, a []T) {
	nn := n + RBFTailLen(kernel, dim)
	for i := range nn {
		for j := range nn {
			var v T
			switch {
			case i < n && j < n:
				v = phi(kernel, dist2(pts[i*dim:(i+1)*dim], pts[j*dim:(j+1)*dim]), shape)
				if i == j {
					v += smoothing
				}
			case i < n:
				v = basis(pts[i*dim:(i+1)*dim], j-n)
			case j < n:
				v = basis(pts[j*dim:(j+1)*dim], i-n)
			}
			a[i*nn+j] = v
		}
	}
}

// RBFValue returns the value of a fitted RBF model at p, in y units. kernel,
// dim, pts and shape are the arguments of RBFFit and coef is the slice that it
// filled. p has dim finite coordinates. The work is O(n) and needs no work
// slice. Errors: InvalidInputError (dim, shape, p, coef), LengthMismatchError
// (p, pts), OutOfRangeError (value).
func RBFValue[T Float](kernel Kernel, dim int, pts, coef []T, shape T, p []T) (T, error) {
	if err := checkDim(dim); err != nil {
		return 0, err
	}
	if err := checkShape(kernel, shape); err != nil {
		return 0, err
	}
	m := RBFTailLen(kernel, dim)
	n := len(coef) - m
	if n <= 0 {
		return 0, &InvalidInputError{"coef", "too short for the kernel"}
	}
	if len(pts) != n*dim {
		return 0, &LengthMismatchError{"pts", n * dim, len(pts)}
	}
	if len(p) != dim {
		return 0, &LengthMismatchError{"p", dim, len(p)}
	}
	for _, t := range p {
		if err := checkPoint("p", t); err != nil {
			return 0, err
		}
	}
	var s T
	for i := range n {
		s = mulAdd(coef[i], phi(kernel, dist2(p, pts[i*dim:(i+1)*dim]), shape), s)
	}
	for k, b := range coef[n:] {
		s = mulAdd(b, basis(p, k), s)
	}
	return finiteValue(s)
}

// IDWValue returns the inverse-distance weighted (Shepard) value at p:
// sum(w_i y_i)/sum(w_i) with w_i = 1/d_i^power. At a data point it returns that
// value exactly; the result lies between the smallest and largest y. power is
// 1 or more (2 is usual). Errors: InvalidInputError (dim, power, p),
// TooFewPointsError, LengthMismatchError (pts, p), NotFiniteError (pts, y),
// OutOfRangeError (value).
func IDWValue[T Float](dim int, pts, y []T, power uint32, p []T) (T, error) {
	if _, err := checkPoints(dim, pts, y); err != nil {
		return 0, err
	}
	if power == 0 {
		return 0, &InvalidInputError{"power", "must be 1 or more"}
	}
	if len(p) != dim {
		return 0, &LengthMismatchError{"p", dim, len(p)}
	}
	for _, t := range p {
		if err := checkPoint("p", t); err != nil {
			return 0, err
		}
	}
	dmin, at := maxValue[T](), 0
	for i := range y {
		d := sqrt(dist2(p, pts[i*dim:(i+1)*dim]))
		if !isFinite(d) {
			return 0, &OutOfRangeError{"value"}
		}
		if d < dmin {
			dmin, at = d, i
		}
	}
	if dmin <= 0 {
		return y[at], nil
	}
	var num, den T
	for i, v := range y {
		ratio := dmin / sqrt(dist2(p, pts[i*dim:(i+1)*dim]))
		w := T(1)
		for range power {
			w = T(w * ratio)
		}
		num = mulAdd(w, v, num)
		den += w
	}
	return finiteValue(num / den)
}
