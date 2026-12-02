package interp

// EndConditionKind selects the end condition of a cubic spline.
type EndConditionKind int

const (
	// EndConditionNotAKnot makes the third derivative continuous at the second and
	// second-last knot. Two points give the line, three the parabola.
	EndConditionNotAKnot EndConditionKind = iota
	// EndConditionNatural sets the second derivative to 0 at both ends.
	EndConditionNatural
	// EndConditionClamped gives the first derivative (y per x) at both ends.
	EndConditionClamped
	// EndConditionSecondDerivative gives the second derivative (y per x squared) at both ends.
	EndConditionSecondDerivative
)

// EndCondition is the end condition of a cubic spline. Left and Right are used
// by the clamped and second-derivative kinds only, and must be finite.
type EndCondition[T Float] struct {
	Kind        EndConditionKind
	Left, Right T
}

// NotAKnot returns the not-a-knot end condition.
func NotAKnot[T Float]() EndCondition[T] { return EndCondition[T]{Kind: EndConditionNotAKnot} }

// Natural returns the natural end condition (second derivative 0 at both ends).
func Natural[T Float]() EndCondition[T] { return EndCondition[T]{Kind: EndConditionNatural} }

// Clamped returns the end condition with first derivatives left and right, in y per x.
func Clamped[T Float](left, right T) EndCondition[T] {
	return EndCondition[T]{EndConditionClamped, left, right}
}

// SecondDerivative returns the end condition with second derivatives left and right,
// in y per x squared.
func SecondDerivative[T Float](left, right T) EndCondition[T] {
	return EndCondition[T]{EndConditionSecondDerivative, left, right}
}

// CubicSplineSlopes writes the slopes d of the C2 cubic spline with end condition end,
// in y per x unit. For h_i=x[i+1]-x[i] and secants s_i, each interior row is
// h_i d[i-1] + 2(h_(i-1)+h_i) d[i] + h_(i-1) d[i+1] = 3(h_i s_(i-1) + h_(i-1) s_i);
// the end rows impose end. A Thomas solve keeps the super-diagonal in work.
// x has length n>=2 (finite, increasing); y and d have length n; work needs n elements.
// Checks in order: x, y, end, d, work.
// Errors: TooFewPointsError, NotFiniteError, NotIncreasingError, LengthMismatchError
// (y or d), InvalidInputError named end (a given value is not finite),
// BufferTooShortError named work, OutOfRangeError named d (a computed slope is not finite).
func CubicSplineSlopes[T Float](x []T, y []T, end EndCondition[T], work []T, d []T) error {
	if err := CheckGrid("x", x, 2); err != nil {
		return err
	}
	n := len(x)
	if err := CheckValues("y", y, n); err != nil {
		return err
	}
	if end.Kind == EndConditionClamped || end.Kind == EndConditionSecondDerivative {
		if !isFinite(end.Left) || !isFinite(end.Right) {
			return &InvalidInputError{"end", "must be finite"}
		}
	}
	if len(d) != n {
		return &LengthMismatchError{"d", n, len(d)}
	}
	if len(work) < n {
		return &BufferTooShortError{"work", n, len(work)}
	}
	if end.Kind == EndConditionNotAKnot && n <= 3 {
		splineSmall(x, y, d)
	} else {
		_, b, c, r := splineRow(x, y, end, 0)
		work[0], d[0] = c/b, r/b
		for i := 1; i < n; i++ {
			a, b, c, r := splineRow(x, y, end, i)
			den := b - T(a*work[i-1])
			work[i] = c / den
			d[i] = (r - T(a*d[i-1])) / den
		}
		for i := n - 2; i >= 0; i-- {
			d[i] -= T(work[i] * d[i+1])
		}
	}
	for _, q := range d {
		if !isFinite(q) {
			return &OutOfRangeError{"d"}
		}
	}
	return nil
}

// splineSmall gives the line (two knots) or the parabola (three knots).
func splineSmall[T Float](x, y, d []T) {
	h0 := x[1] - x[0]
	s0 := (y[1] - y[0]) / h0
	if len(x) == 2 {
		d[0], d[1] = s0, s0
		return
	}
	h1 := x[2] - x[1]
	s1 := (y[2] - y[1]) / h1
	q := (s1 - s0) / (h0 + h1)
	d[0] = s0 - T(q*h0)
	d[1] = s0 + T(q*h0)
	d[2] = s0 + T(q*(h0+T(2*h1)))
}

func splineRow[T Float](x, y []T, end EndCondition[T], i int) (a, b, c, r T) {
	n := len(x)
	secant := func(j int) T { return (y[j+1] - y[j]) / (x[j+1] - x[j]) }
	if i > 0 && i < n-1 {
		hl, hr := x[i]-x[i-1], x[i+1]-x[i]
		return hr, T(2 * (hl + hr)), hl, T(3 * (T(hr*secant(i-1)) + T(hl*secant(i))))
	}
	leftEnd := i == 0
	j := n - 2
	if leftEnd {
		j = 0
	}
	h := x[j+1] - x[j]
	s := secant(j)
	switch end.Kind {
	case EndConditionClamped:
		r = end.Right
		if leftEnd {
			r = end.Left
		}
		return 0, 1, 0, r
	case EndConditionNatural, EndConditionSecondDerivative:
		r = T(3 * s)
		if end.Kind == EndConditionSecondDerivative {
			if leftEnd {
				r = T(3*s) - T(end.Left*h)/2
			} else {
				r = T(3*s) + T(end.Right*h)/2
			}
		}
		if leftEnd {
			return 0, 2, 1, r
		}
		return 1, 2, 0, r
	case EndConditionNotAKnot: // handled below
	}
	k := n - 3
	if leftEnd {
		k = 1
	}
	otherH := x[k+1] - x[k]
	hs := h + otherH
	r = T(T((h+T(2*hs))*(otherH/hs))*s) + T(T(h*(h/hs))*secant(k))
	if leftEnd {
		return 0, otherH, hs, r
	}
	return hs, otherH, 0, r
}
