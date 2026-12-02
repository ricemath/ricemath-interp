package interp

import (
	"math"
	"testing"
)

func cubicReplays[T Float](t *testing.T) {
	t.Helper()
	points := replayPoints(t, "hermite", func(in replayInput[T]) ([3]T, error) {
		c, err := NewPiecewiseCubic(in.x, in.y, in.extra, in.ext)
		if err != nil {
			return [3]T{}, err
		}
		return c.Eval(in.t)
	})
	integrals := replayIntegrals(t, "hermite", func(in replayInput[T]) (T, error) {
		c, err := NewPiecewiseCubic(in.x, in.y, in.extra, in.ext)
		if err != nil {
			return 0, err
		}
		return c.Integral(in.a, in.b)
	})
	equal(t, []int{points.rows, points.errorRows}, []int{196, 28})
	want := 60
	if is32[T]() {
		want = 55
	}
	equal(t, []int{integrals.rows, integrals.errorRows}, []int{want, 10})
	t.Logf("points: %+v; integrals: %+v", points, integrals)
}

func TestPiecewiseCubicReplays(t *testing.T) {
	t.Run("f64", cubicReplays[float64])
	t.Run("f32", cubicReplays[float32])
}

func TestPiecewiseCubicKnotsAndAccessors(t *testing.T) {
	x := []float64{-1, -0.25, 0.5, 2, 2.125}
	y, d := []float64{3, -1.5, 0.25, 0.25, 9}, []float64{1, -2, 0, 4.5, -3}
	c := must(NewPiecewiseCubic(x, y, d, ExtrapolateError))
	equal(t, c.Knots(), x)
	equal(t, c.Values(), y)
	equal(t, c.Slopes(), d)
	equal(t, c.Extrapolate(), ExtrapolateError)
	for i, q := range x {
		v := must(c.Eval(q))
		if i < len(x)-1 {
			equal(t, v[0], y[i])
			equal(t, v[1], d[i])
		} else {
			equal(t, math.Abs(v[0]-y[i]) <= 64*epsilon[float64]()*9, true)
			equal(t, math.Abs(v[1]-d[i]) <= 64*epsilon[float64]()*80, true)
		}
		equal(t, must(c.Value(q)), v[0])
		equal(t, must(c.Derivative(q)), v[1])
		equal(t, must(c.SecondDerivative(q)), v[2])
	}
	_, err := c.Value(2.25)
	equal(t, err, &OutsideGridError{})
	// Unequal curvatures prove that an interior knot uses the right piece.
	r := must(NewPiecewiseCubic([]float64{0, 1, 2}, []float64{0, 1, 0}, []float64{1, 0, -1}, ExtrapolateError))
	equal(t, must(r.SecondDerivative(1)), -4.0)
}

func TestPiecewiseCubicIntegralIsAdditiveAndChangesSign(t *testing.T) {
	c := must(NewPiecewiseCubic([]float64{-1, -0.25, 0.5, 2, 2.125}, []float64{3, -1.5, 0.25, 0.25, 9}, []float64{1, -2, 0, 4.5, -3}, ExtrapolateEndPiece))
	cuts := []float64{-2, -1, -0.5, 0.5, 1.75, 2, 2.125, 2.5}
	for _, a := range cuts {
		for _, b := range cuts {
			ab := must(c.Integral(a, b))
			equal(t, must(c.Integral(b, a)), -ab)
			for _, e := range cuts {
				be, ae := must(c.Integral(b, e)), must(c.Integral(a, e))
				if math.Abs(ab+be-ae) > 64*epsilon[float64]()*4000 {
					t.Errorf("additivity: %v %v %v", a, b, e)
				}
			}
		}
	}
}

func cubicReproduced[T Float](t *testing.T) {
	t.Helper()
	p := func(q T) T { return 2 - q + T(T(0.5*q)*q) - T(T(T(0.125*q)*q)*q) }
	dp := func(q T) T { return -1 + q - T(T(0.375*q)*q) }
	x := []T{-2, -0.5, 0, 1, 3}
	y, d := make([]T, len(x)), make([]T, len(x))
	for i, q := range x {
		y[i], d[i] = p(q), dp(q)
	}
	c := must(NewPiecewiseCubic(x, y, d, ExtrapolateEndPiece))
	for k := 0; k <= 40; k++ {
		q := T(-3) + T(T(0.15625)*T(k))
		v, want := must(c.Eval(q)), [3]T{p(q), dp(q), 1 - T(0.75*q)}
		for i := range v {
			if abs(v[i]-want[i]) > 16*epsilon[T]()*40 {
				t.Errorf("cubic at %v: %v, want %v", q, v, want)
			}
		}
	}
}

func TestPiecewiseCubicReproducesCubic(t *testing.T) {
	t.Run("f64", cubicReproduced[float64])
	t.Run("f32", cubicReproduced[float32])
}

func TestPiecewiseCubicLocalForm(t *testing.T) {
	equal(t, hermiteLocal([2]float64{1, 2}, [2]float64{1, 8}, [2]float64{3, 12}, 1.5), [3]float64{3.375, 6.75, 9})
	equal(t, hermiteLocal([2]float32{1, 2}, [2]float32{1, 8}, [2]float32{3, 12}, 3), [3]float32{27, 27, 18})
}

func TestPiecewiseCubicConstructorChecksInOrder(t *testing.T) {
	unit, nan := []float64{0, 1}, math.NaN()
	for _, tc := range []struct {
		x, y, d []float64
		want    error
	}{
		{nil, nil, nil, &TooFewPointsError{"x", 0, 2}},
		{[]float64{0, nan}, nil, nil, &NotFiniteError{"x", 1}},
		{[]float64{1, 1}, nil, nil, &NotIncreasingError{"x", 1}},
		{unit, nil, nil, &LengthMismatchError{"y", 2, 0}},
		{unit, []float64{nan, 0}, nil, &NotFiniteError{"y", 0}},
		{unit, unit, nil, &LengthMismatchError{"d", 2, 0}},
		{unit, unit, []float64{0, nan}, &NotFiniteError{"d", 1}},
	} {
		_, err := NewPiecewiseCubic(tc.x, tc.y, tc.d, ExtrapolateError)
		equal(t, err, tc.want)
	}
}

func TestPiecewiseCubicChecksAndRules(t *testing.T) {
	c := must(NewPiecewiseCubic([]float64{0, 1, 2}, []float64{0, 1, 0}, []float64{0, 0, 0}, ExtrapolateError))
	for _, tc := range []struct {
		a, b float64
		want error
	}{
		{-1, 1, &OutsideGridError{}},
		{0, 3, &OutsideGridError{}},
		{math.NaN(), 1, &InvalidInputError{"a", "must be finite"}},
		{0, math.NaN(), &InvalidInputError{"b", "must be finite"}},
		{-1, math.NaN(), &OutsideGridError{}},
		{math.Inf(1), math.NaN(), &InvalidInputError{"a", "must be finite"}},
	} {
		_, err := c.Integral(tc.a, tc.b)
		equal(t, err, tc.want)
	}
	equal(t, must(c.Integral(0.5, 0.5)), 0.0)
	for _, q := range []float64{math.NaN(), math.Inf(1), -1} {
		want := error(&InvalidInputError{"t", "must be finite"})
		if q == -1 {
			want = &OutsideGridError{}
		}
		_, err := c.Eval(q)
		equal(t, err, want)
	}
}

func TestPiecewiseCubicOverflow(t *testing.T) {
	// Even a finite value is rejected if a derivative overflows, as in Eval.
	c := must(NewPiecewiseCubic([]float64{0, 1}, []float64{0, 0}, []float64{math.MaxFloat64, 0}, ExtrapolateEndPiece))
	for _, f := range []func(float64) (float64, error){c.Value, c.Derivative, c.SecondDerivative} {
		_, err := f(0)
		equal(t, err, &OutOfRangeError{"value"})
	}
	_, err := c.Integral(0, 1)
	equal(t, err, &OutOfRangeError{"value"})
}
