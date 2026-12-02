package interp

// PiecewiseCubic borrows knots x, values y and slopes d without allocation.
// On piece i, h=x[i+1]-x[i], u=t-x[i], delta=(y[i+1]-y[i])/h,
// c2=(3*delta-2*d[i]-d[i+1])/h, c3=(d[i]+d[i+1]-2*delta)/(h*h),
// and p=y[i]+u*(d[i]+u*(c2+u*c3)). Units are y, y/x and y/x².
// Construct with NewPiecewiseCubic; keep borrowed slices unchanged while in use.
// Evaluation errors are InvalidInputError, OutsideGridError or OutOfRangeError.
type PiecewiseCubic[T Float] struct {
	x, y, d     []T
	extrapolate Extrapolate
}

// NewPiecewiseCubic checks x, then y, then d and borrows the slices.
// x needs at least two finite, increasing knots; y and d each need len(x).
// d is dy/dx, in y units per x unit. The polynomial is documented on PiecewiseCubic.
// Errors: TooFewPointsError, NotFiniteError, NotIncreasingError for x;
// LengthMismatchError or NotFiniteError for y, then d.
func NewPiecewiseCubic[T Float](x, y, d []T, extrapolate Extrapolate) (PiecewiseCubic[T], error) {
	if err := CheckGrid("x", x, 2); err != nil {
		return PiecewiseCubic[T]{}, err
	}
	if err := CheckValues("y", y, len(x)); err != nil {
		return PiecewiseCubic[T]{}, err
	}
	if err := CheckValues("d", d, len(x)); err != nil {
		return PiecewiseCubic[T]{}, err
	}
	return PiecewiseCubic[T]{x, y, d, extrapolate}, nil
}

// Knots returns borrowed x, in coordinate units; no calculation or errors.
func (c PiecewiseCubic[T]) Knots() []T { return c.x }

// Values returns borrowed y=p(x), in value units; no errors.
func (c PiecewiseCubic[T]) Values() []T { return c.y }

// Slopes returns borrowed d=p′(x), in y/x units; no errors.
func (c PiecewiseCubic[T]) Slopes() []T { return c.d }

// Extrapolate returns the dimensionless outside-grid rule; no calculation or errors.
func (c PiecewiseCubic[T]) Extrapolate() Extrapolate { return c.extrapolate }

// Eval returns [p(t), p′(t), p″(t)], in y, y/x and y/x² units.
// It uses the local polynomial of PiecewiseCubic; interior knots use the right piece.
// Errors: InvalidInputError named t for nonfinite t, OutsideGridError under
// ExtrapolateError, or OutOfRangeError named value if any result is nonfinite.
func (c PiecewiseCubic[T]) Eval(t T) ([3]T, error) {
	i, err := locate("t", c.x, t, c.extrapolate)
	if err != nil {
		return [3]T{}, err
	}
	v := hermiteLocal([2]T{c.x[i], c.x[i+1]}, [2]T{c.y[i], c.y[i+1]}, [2]T{c.d[i], c.d[i+1]}, t)
	for _, q := range v {
		if !isFinite(q) {
			return [3]T{}, &OutOfRangeError{"value"}
		}
	}
	return v, nil
}

// Value returns p(t), in y units, using Eval and all its error checks.
// Errors: InvalidInputError, OutsideGridError, OutOfRangeError; see Eval.
func (c PiecewiseCubic[T]) Value(t T) (T, error) {
	v, err := c.Eval(t)
	return v[0], err
}

// Derivative returns p′(t), in y/x units, using Eval and all its error checks.
// Errors: InvalidInputError, OutsideGridError, OutOfRangeError; see Eval.
func (c PiecewiseCubic[T]) Derivative(t T) (T, error) {
	v, err := c.Eval(t)
	return v[1], err
}

// SecondDerivative returns p″(t), in y/x² units, using Eval and all its error checks.
// At an interior knot it uses the right piece.
// Errors: InvalidInputError, OutsideGridError, OutOfRangeError; see Eval.
func (c PiecewiseCubic[T]) SecondDerivative(t T) (T, error) {
	v, err := c.Eval(t)
	return v[2], err
}

// Integral returns the integral from a to b, in y*x units; reversing limits negates it.
// It sums partial antiderivatives u*(y0+u*(d0/2+u*(c2/3+u*c3/4)))
// and whole pieces h*(y0+y1)/2+h*h*(d0-d1)/12, in grid order.
// Errors: InvalidInputError or OutsideGridError for a, then b as in Eval;
// OutOfRangeError named value if the result is nonfinite.
func (c PiecewiseCubic[T]) Integral(a, b T) (T, error) {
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

func (c PiecewiseCubic[T]) integralUp(a, b T) T {
	ia, ib := FindInterval(c.x, a), FindInterval(c.x, b)
	if ia == ib {
		return c.part(ia, b-c.x[ia]) - c.part(ia, a-c.x[ia])
	}
	total := c.full(ia) - c.part(ia, a-c.x[ia])
	for i := ia + 1; i < ib; i++ {
		total += c.full(i)
	}
	return total + c.part(ib, b-c.x[ib])
}

func (c PiecewiseCubic[T]) part(i int, u T) T {
	y0, d0, d1 := c.y[i], c.d[i], c.d[i+1]
	h := c.x[i+1] - c.x[i]
	delta := (c.y[i+1] - y0) / h
	c2 := (T(3*delta) - T(2*d0) - d1) / h
	c3 := (d0 + d1 - T(2*delta)) / T(h*h)
	return T(u * (y0 + T(u*(d0/2+T(u*(c2/3+T(u*c3)/4))))))
}

func (c PiecewiseCubic[T]) full(i int) T {
	h := c.x[i+1] - c.x[i]
	return T(h*(c.y[i]+c.y[i+1]))/2 + T(T(h*h)*(c.d[i]-c.d[i+1]))/12
}

func hermiteLocal[T Float](x, y, d [2]T, t T) [3]T {
	h, u := x[1]-x[0], t-x[0]
	delta := (y[1] - y[0]) / h
	c2 := (T(3*delta) - T(2*d[0]) - d[1]) / h
	c3 := (d[0] + d[1] - T(2*delta)) / T(h*h)
	return [3]T{
		y[0] + T(u*(d[0]+T(u*(c2+T(u*c3))))),
		d[0] + T(u*(T(2*c2)+T(T(3*c3)*u))),
		T(2*c2) + T(T(6*c3)*u),
	}
}
