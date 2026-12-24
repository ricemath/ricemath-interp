package interp

import "math"

// This file ports the smoothing splines of the Rust module smoothing. Products that
// feed a sum are written T(a*b) + c so that no fused multiply-add changes the bits.

// SmoothingFit is the result of a smoothing spline: the smoothing parameter Lambda that
// was used (in x^3 units: weights times y squared per x^3 for the penalty), the effective
// degrees of freedom Edf (between 2 and n) and the weighted squared error Sse (y squared times weight).
type SmoothingFit[T Float] struct {
	Lambda, Edf, Sse T
}

// SmoothingSplineWorkLen returns the work length for n points: 7n.
func SmoothingSplineWorkLen(n int) int { return n * 7 }

func rdAt[T Float](v []T, i int) T {
	if i < 0 || i >= len(v) {
		return 0
	}
	return v[i]
}

func wrAt[T Float](v []T, i int, x T) {
	if i >= 0 && i < len(v) {
		v[i] = x
	}
}

func smIW[T Float](w []T, i int) T {
	if w == nil {
		return 1
	}
	return 1 / rdAt(w, i)
}

func smInvH[T Float](x []T, i int) T { return 1 / (rdAt(x, i+1) - rdAt(x, i)) }

func smQ[T Float](x []T, j, r int) T {
	switch r {
	case 0:
		return smInvH(x, j)
	case 1:
		return -(smInvH(x, j) + smInvH(x, j+1))
	case 2:
		return smInvH(x, j+1)
	}
	return 0
}

func smB[T Float](x, w []T, j, d int) T {
	var s T
	for r := d; r < 3; r++ {
		s = T(T(smQ(x, j, r)*smQ(x, j+d, r-d))*smIW(w, j+r)) + s
	}
	return s
}

func smCheck[T Float](x, y, w, fit, slopes, work []T) (int, error) {
	if err := CheckGrid("x", x, 3); err != nil {
		return 0, err
	}
	n := len(x)
	if err := CheckValues("y", y, n); err != nil {
		return 0, err
	}
	if w != nil {
		if err := CheckValues("w", w, n); err != nil {
			return 0, err
		}
		for _, v := range w {
			if v <= 0 {
				return 0, &InvalidInputError{"w", "weights must be greater than 0"}
			}
		}
	}
	if len(fit) != n {
		return 0, &LengthMismatchError{"fit", n, len(fit)}
	}
	if len(slopes) != n {
		return 0, &LengthMismatchError{"slopes", n, len(slopes)}
	}
	if need := SmoothingSplineWorkLen(n); len(work) < need {
		return 0, &BufferTooShortError{"work", need, len(work)}
	}
	return n - 2, nil
}

func smLambdaScale[T Float](x, w []T, m int) T {
	var tr, tb T
	for j := 0; j < m; j++ {
		tr += (1/smInvH(x, j) + 1/smInvH(x, j+1)) / 3
		tb += smB(x, w, j, 0)
	}
	return tr / tb
}

type smSolved[T Float] struct{ lambda, sse, dofRes T }

func smAssemble[T Float](x, y, w []T, lambda T, work []T, m int) {
	g0 := 3 * m
	for j := 0; j < m; j++ {
		rd0 := (1/smInvH(x, j) + 1/smInvH(x, j+1)) / 3
		wrAt(work, j, rd0+T(lambda*smB(x, w, j, 0)))
		var a1, a2 T
		if j+1 < m {
			a1 = 1/smInvH(x, j+1)/(2*3) + T(lambda*smB(x, w, j, 1))
			if j+2 < m {
				a2 = T(lambda * smB(x, w, j, 2))
			}
		}
		wrAt(work, m+j, a1)
		wrAt(work, 2*m+j, a2)
		var s T
		for r := 0; r < 3; r++ {
			s = T(smQ(x, j, r)*rdAt(y, j+r)) + s
		}
		wrAt(work, g0+j, s)
	}
}

func smFactor[T Float](work []T, m int) error {
	g0 := 3 * m
	for j := 0; j < m; j++ {
		d := rdAt(work, j)
		if d <= 0 || !isFinite(d) {
			return &OutOfRangeError{"lambda"}
		}
		c1, c2 := rdAt(work, m+j), rdAt(work, 2*m+j)
		l1, l2 := c1/d, c2/d
		if j+1 < m {
			wrAt(work, j+1, rdAt(work, j+1)-T(l1*c1))
			wrAt(work, m+j+1, rdAt(work, m+j+1)-T(l2*c1))
		}
		if j+2 < m {
			wrAt(work, j+2, rdAt(work, j+2)-T(l2*c2))
		}
		wrAt(work, m+j, l1)
		wrAt(work, 2*m+j, l2)
	}
	for j := 0; j < m; j++ {
		u := rdAt(work, g0+j)
		wrAt(work, g0+j+1, rdAt(work, g0+j+1)-T(rdAt(work, m+j)*u))
		if j+2 < m {
			wrAt(work, g0+j+2, rdAt(work, g0+j+2)-T(rdAt(work, 2*m+j)*u))
		}
	}
	for j := m - 1; j >= 0; j-- {
		v := rdAt(work, g0+j) / rdAt(work, j)
		v -= T(rdAt(work, m+j) * rdAt(work, g0+j+1))
		v -= T(rdAt(work, 2*m+j) * rdAt(work, g0+j+2))
		wrAt(work, g0+j, v)
	}
	return nil
}

func smSolve[T Float](x, y, w []T, lambda T, work []T, m int) (smSolved[T], error) {
	smAssemble(x, y, w, lambda, work, m)
	if err := smFactor(work, m); err != nil {
		return smSolved[T]{}, err
	}
	g0, z := 3*m, 4*m
	for i := m - 1; i >= 0; i-- {
		l1, l2 := rdAt(work, m+i), rdAt(work, 2*m+i)
		z1 := -(T(l1*rdAt(work, z+i+1)) + T(l2*rdAt(work, z+m+i+1)))
		z2 := -(T(l1*rdAt(work, z+m+i+1)) + T(l2*rdAt(work, z+i+2)))
		wrAt(work, z+m+i, z1)
		wrAt(work, z+2*m+i, z2)
		wrAt(work, z+i, 1/rdAt(work, i)-T(l1*z1)-T(l2*z2))
	}
	n := m + 2
	var tr, ss T
	for i := 0; i < n; i++ {
		first := max(i-2, 0)
		last := min(i, max(m-1, 0))
		var quad, v T
		for j := first; j <= last; j++ {
			qj := smQ(x, j, i-j)
			v = T(qj*rdAt(work, g0+j)) + v
			for k := first; k <= last; k++ {
				lo, hi := min(j, k), max(j, k)
				quad = T(T(qj*smQ(x, k, i-k))*rdAt(work, z+(hi-lo)*m+lo)) + quad
			}
		}
		c := smIW(w, i)
		tr = T(c*quad) + tr
		ss = T(T(c*v)*v) + ss
	}
	sse := T(T(lambda*lambda) * ss)
	dofRes := T(lambda * tr)
	if !isFinite(sse) || !isFinite(dofRes) {
		return smSolved[T]{}, &OutOfRangeError{"lambda"}
	}
	return smSolved[T]{lambda, sse, dofRes}, nil
}

func smEmit[T Float](x, y, w []T, s smSolved[T], work, fit, slopes []T) (SmoothingFit[T], error) {
	n := len(x)
	m := n - 2
	lambda := s.lambda
	g0 := 3 * m
	gam := func(p int) T {
		if p == 0 || p > m {
			return 0
		}
		return rdAt(work, g0+p-1)
	}
	for i := 0; i < n; i++ {
		first := max(i-2, 0)
		last := min(i, max(m-1, 0))
		var v T
		for j := first; j <= last; j++ {
			v = T(smQ(x, j, i-j)*rdAt(work, g0+j)) + v
		}
		wrAt(fit, i, rdAt(y, i)-T(T(lambda*v)*smIW(w, i)))
	}
	for i := 0; i < n-1; i++ {
		h := rdAt(x, i+1) - rdAt(x, i)
		secant := (rdAt(fit, i+1) - rdAt(fit, i)) / h
		d := secant - T(h*(2*gam(i)+gam(i+1)))/(2*3)
		wrAt(slopes, i, d)
		if i+2 == n {
			dl := secant + T(h*(gam(i)+2*gam(i+1)))/(2*3)
			wrAt(slopes, i+1, dl)
		}
	}
	for i := range fit {
		if !isFinite(fit[i]) || !isFinite(slopes[i]) {
			return SmoothingFit[T]{}, &OutOfRangeError{"fit"}
		}
	}
	return SmoothingFit[T]{s.lambda, T(n) - s.dofRes, s.sse}, nil
}

// SmoothingSplineLambda fits the natural cubic smoothing spline of the points (x, y) for
// the smoothing parameter lambda, which minimises sum w_i (y_i-g_i)^2 + lambda * integral g”^2.
// x is strictly increasing with at least 3 points. w is nil (unit weights) or has one
// weight above 0 per point. fit receives the fitted values (y unit) and slopes the slopes
// (y per x) at the knots; both have n values and are the y and d of a piecewise cubic.
// work needs SmoothingSplineWorkLen(n) values. lambda is finite and not negative.
// Errors: TooFewPointsError, NotIncreasingError, NotFiniteError, LengthMismatchError
// (y, w, fit, slopes), BufferTooShortError named work, InvalidInputError (w, lambda), OutOfRangeError.
func SmoothingSplineLambda[T Float](x, y, w []T, lambda T, fit, slopes, work []T) (SmoothingFit[T], error) {
	m, err := smCheck(x, y, w, fit, slopes, work)
	if err != nil {
		return SmoothingFit[T]{}, err
	}
	if !isFinite(lambda) || lambda < 0 {
		return SmoothingFit[T]{}, &InvalidInputError{"lambda", "must be finite and not negative"}
	}
	s, err := smSolve(x, y, w, lambda, work, m)
	if err != nil {
		return SmoothingFit[T]{}, err
	}
	return smEmit(x, y, w, s, work, fit, slopes)
}

func smDecades[T Float]() int {
	if is32[T]() {
		return 24 / 4
	}
	return 53 / 4
}

func smPow10[T Float](d int) T {
	p := T(1)
	for range d {
		p = T(p * 10)
	}
	return p
}

func smGeo[T Float](a, b T) T { return T(T(sqrt(a)) * sqrt(b)) }

// SmoothingSplineSse finds lambda so that the weighted squared error equals target
// (y squared times weight), then fits as SmoothingSplineLambda. target is finite and above 0
// and lies between the error at the smallest and the largest lambda of the search.
// Errors: those of SmoothingSplineLambda, InvalidInputError named target.
func SmoothingSplineSse[T Float](x, y, w []T, target T, fit, slopes, work []T) (SmoothingFit[T], error) {
	m, err := smCheck(x, y, w, fit, slopes, work)
	if err != nil {
		return SmoothingFit[T]{}, err
	}
	if !isFinite(target) || target <= 0 {
		return SmoothingFit[T]{}, &InvalidInputError{"target", "must be finite and greater than 0"}
	}
	span := smPow10[T](smDecades[T]())
	l0 := smLambdaScale(x, w, m)
	lo, hi := l0/span, T(l0*span)
	s, err := smSolve(x, y, w, lo, work, m)
	if err != nil {
		return SmoothingFit[T]{}, err
	}
	if s.sse >= target {
		return SmoothingFit[T]{}, &InvalidInputError{"target", "below the error at the smallest lambda of the search: use lambda 0"}
	}
	if s, err = smSolve(x, y, w, hi, work, m); err != nil {
		return SmoothingFit[T]{}, err
	}
	if s.sse <= target {
		return SmoothingFit[T]{}, &InvalidInputError{"target", "not below the squared error of the least-squares line"}
	}
	for range 100 {
		mid := smGeo(lo, hi)
		if s, err = smSolve(x, y, w, mid, work, m); err != nil {
			return SmoothingFit[T]{}, err
		}
		if s.sse < target {
			lo = mid
		} else {
			hi = mid
		}
	}
	if s, err = smSolve(x, y, w, smGeo(lo, hi), work, m); err != nil {
		return SmoothingFit[T]{}, err
	}
	return smEmit(x, y, w, s, work, fit, slopes)
}

func smGcvScore[T Float](x, y, w []T, lambda T, work []T, m int) (T, error) {
	s, err := smSolve(x, y, w, lambda, work, m)
	if err != nil {
		return 0, err
	}
	if s.dofRes > 0 {
		return T(T(m+2)*s.sse) / T(s.dofRes*s.dofRes), nil
	}
	return maxFloat[T](), nil
}

func maxFloat[T Float]() T {
	if is32[T]() {
		return T(math.MaxFloat32)
	}
	big := math.MaxFloat64
	return T(big)
}

func smGcvRefine[T Float](x, y, w, work []T, m int, br [3]T, vb T) (T, error) {
	a, b, cc := br[0], br[1], br[2]
	for range 30 {
		l, r := smGeo(a, b), smGeo(b, cc)
		vl, err := smGcvScore(x, y, w, l, work, m)
		if err != nil {
			return 0, err
		}
		vr, err := smGcvScore(x, y, w, r, work, m)
		if err != nil {
			return 0, err
		}
		switch {
		case vl < vb && vl <= vr:
			cc, b, vb = b, l, vl
		case vr < vb:
			a, b, vb = b, r, vr
		default:
			a, cc = l, r
		}
	}
	return b, nil
}

// SmoothingSplineGcv chooses lambda by generalised cross-validation, then fits as
// SmoothingSplineLambda. The result carries the chosen Lambda. Errors: those of SmoothingSplineLambda.
func SmoothingSplineGcv[T Float](x, y, w []T, fit, slopes, work []T) (SmoothingFit[T], error) {
	m, err := smCheck(x, y, w, fit, slopes, work)
	if err != nil {
		return SmoothingFit[T]{}, err
	}
	d := smDecades[T]()
	step := sqrt(T(10))
	l0 := smLambdaScale(x, w, m)
	lo := l0 / smPow10[T](d)
	best, bestV, last := lo, maxFloat[T](), lo
	lam := lo
	for k := 0; k <= 4*d; k++ {
		v, err := smGcvScore(x, y, w, lam, work, m)
		if err != nil {
			return SmoothingFit[T]{}, err
		}
		if v < bestV {
			best, bestV = lam, v
		}
		last = lam
		if k < 4*d {
			lam = T(lam * step)
		}
	}
	a, cc, b, vb := best, best, best, bestV
	if best > lo {
		a = best / step
	}
	if best < last {
		cc = T(best * step)
	}
	b, err = smGcvRefine(x, y, w, work, m, [3]T{a, b, cc}, vb)
	if err != nil {
		return SmoothingFit[T]{}, err
	}
	s, err := smSolve(x, y, w, b, work, m)
	if err != nil {
		return SmoothingFit[T]{}, err
	}
	return smEmit(x, y, w, s, work, fit, slopes)
}
