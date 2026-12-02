package interp

// Linear borrows knots x and values y without allocation. On piece i,
// p(t)=y[i]+((t-x[i])/(x[i+1]-x[i]))*(y[i+1]-y[i]), in y units.
// Construct with NewLinear and keep the borrowed slices unchanged while in use.
// Evaluation errors are InvalidInputError, OutsideGridError and OutOfRangeError.
type Linear[T Float] struct {
	x, y        []T
	extrapolate Extrapolate
}

// NewLinear checks x, then y and borrows the slices for the formula on Linear.
// x needs at least two finite, strictly increasing knots in coordinate units;
// y needs len(x) finite values in value units.
// Errors: TooFewPointsError, NotFiniteError or NotIncreasingError for x;
// LengthMismatchError or NotFiniteError for y.
func NewLinear[T Float](x, y []T, extrapolate Extrapolate) (Linear[T], error) {
	if err := CheckGrid("x", x, 2); err != nil {
		return Linear[T]{}, err
	}
	if err := CheckValues("y", y, len(x)); err != nil {
		return Linear[T]{}, err
	}
	return Linear[T]{x, y, extrapolate}, nil
}

// Knots returns borrowed x in coordinate units; no calculation or errors.
func (c Linear[T]) Knots() []T { return c.x }

// Values returns borrowed y=p(x) in value units; no errors.
func (c Linear[T]) Values() []T { return c.y }

// Extrapolate returns the dimensionless outside-grid rule; no calculation or errors.
func (c Linear[T]) Extrapolate() Extrapolate { return c.extrapolate }

// Eval returns [p(t),p′(t)] in y and y/x units, using the formula on Linear
// and p′=(y[i+1]-y[i])/(x[i+1]-x[i]). Interior knots use the right piece.
// Errors: InvalidInputError named t for nonfinite t; OutsideGridError under
// ExtrapolateError; OutOfRangeError named value if either result is nonfinite.
func (c Linear[T]) Eval(t T) ([2]T, error) {
	i, err := locate("t", c.x, t, c.extrapolate)
	if err != nil {
		return [2]T{}, err
	}
	h, dy := c.x[i+1]-c.x[i], c.y[i+1]-c.y[i]
	s := (t - c.x[i]) / h
	v := [2]T{c.y[i] + T(s*dy), dy / h}
	for _, q := range v {
		if !isFinite(q) {
			return [2]T{}, &OutOfRangeError{"value"}
		}
	}
	return v, nil
}

// Value returns p(t) in y units through Eval, including both result checks.
// Errors: InvalidInputError, OutsideGridError and OutOfRangeError; see Eval.
func (c Linear[T]) Value(t T) (T, error) { v, err := c.Eval(t); return v[0], err }

// Derivative returns p′(t) in y/x units through Eval, including both result checks.
// Errors: InvalidInputError, OutsideGridError and OutOfRangeError; see Eval.
func (c Linear[T]) Derivative(t T) (T, error) { v, err := c.Eval(t); return v[1], err }

// Integral returns the integral from a to b in y*x units; reversed limits negate it.
// Whole pieces add h*(y[i]+y[i+1])/2; partial pieces use
// u*(y[i]+(u/h)*(y[i+1]-y[i])/2), where u=t-x[i].
// Errors: InvalidInputError or OutsideGridError for a, then b as in Eval;
// OutOfRangeError named value if the result is nonfinite.
func (c Linear[T]) Integral(a, b T) (T, error) {
	if _, err := locate("a", c.x, a, c.extrapolate); err != nil {
		return 0, err
	}
	if _, err := locate("b", c.x, b, c.extrapolate); err != nil {
		return 0, err
	}
	var v T
	if b < a {
		v = -c.integralUp(b, a)
	} else {
		v = c.integralUp(a, b)
	}
	if !isFinite(v) {
		return 0, &OutOfRangeError{"value"}
	}
	return v, nil
}

func (c Linear[T]) integralUp(a, b T) T {
	ia, ib := FindInterval(c.x, a), FindInterval(c.x, b)
	if ia == ib {
		return c.part(ia, b-c.x[ia]) - c.part(ia, a-c.x[ia])
	}
	full := func(i int) T { return T((c.x[i+1]-c.x[i])*(c.y[i]+c.y[i+1])) / 2 }
	total := full(ia) - c.part(ia, a-c.x[ia])
	for i := ia + 1; i < ib; i++ {
		total += full(i)
	}
	return total + c.part(ib, b-c.x[ib])
}

func (c Linear[T]) part(i int, u T) T {
	h := c.x[i+1] - c.x[i]
	return T(u * (c.y[i] + T((u/h)*(c.y[i+1]-c.y[i]))/2))
}
