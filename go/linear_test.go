package interp

import (
	"math"
	"testing"
)

func linearReplays[T Float](t *testing.T) {
	t.Helper()
	p := replayPoints(t, "linear", func(in replayInput[T]) ([3]T, error) {
		c, err := NewLinear(in.x, in.y, in.ext)
		if err != nil {
			return [3]T{}, err
		}
		v, err := c.Eval(in.t)
		return [3]T{v[0], v[1], 0}, err
	})
	r := replayIntegrals(t, "linear", func(in replayInput[T]) (T, error) {
		c, err := NewLinear(in.x, in.y, in.ext)
		if err != nil {
			return 0, err
		}
		return c.Integral(in.a, in.b)
	})
	equal(t, []int{p.rows, p.errorRows}, []int{195, 27})
	n := 60
	if is32[T]() {
		n = 55
	}
	equal(t, []int{r.rows, r.errorRows}, []int{n, 10})
	t.Logf("points: %+v; integrals: %+v", p, r)
}

func TestLinearReplays(t *testing.T) {
	t.Run("f64", linearReplays[float64])
	t.Run("f32", linearReplays[float32])
}

func TestLinearKnotsAndRightSecants(t *testing.T) {
	x, y := []float64{-1, -0.25, 0.5, 2, 2.125, 7}, []float64{3, -1.5, 0.25, 0.25, 9, -4}
	c := must(NewLinear(x, y, ExtrapolateError))
	equal(t, c.Knots(), x)
	equal(t, c.Values(), y)
	equal(t, c.Extrapolate(), ExtrapolateError)
	for i, q := range x {
		v := must(c.Value(q))
		if i < len(x)-1 {
			equal(t, v, y[i])
		} else {
			equal(t, math.Abs(v-y[i]) <= 2*epsilon[float64]()*9, true)
		}
		k := min(i, len(x)-2)
		equal(t, must(c.Derivative(q)), (y[k+1]-y[k])/(x[k+1]-x[k]))
	}
	_, err := c.Value(7.5)
	equal(t, err, &OutsideGridError{})
}

func TestLinearIntegralIsAdditiveAndChangesSign(t *testing.T) {
	c := must(NewLinear([]float64{-1, -0.25, 0.5, 2, 2.125, 7}, []float64{3, -1.5, 0.25, 0.25, 9, -4}, ExtrapolateEndPiece))
	cuts := []float64{-2, -1, -0.5, 0.5, 1.75, 2, 6, 8}
	for _, a := range cuts {
		for _, b := range cuts {
			ab := must(c.Integral(a, b))
			equal(t, must(c.Integral(b, a)), -ab)
			for _, e := range cuts {
				be, ae := must(c.Integral(b, e)), must(c.Integral(a, e))
				equal(t, math.Abs(ab+be-ae) <= 64*epsilon[float64]()*4000, true)
			}
		}
	}
}

func TestLinearChecksAndRules(t *testing.T) {
	unit, nan := []float64{0, 1}, math.NaN()
	for _, tc := range []struct {
		x, y []float64
		want error
	}{
		{nil, nil, &TooFewPointsError{"x", 0, 2}},
		{[]float64{0, nan}, nil, &NotFiniteError{"x", 1}},
		{[]float64{1, 1}, nil, &NotIncreasingError{"x", 1}},
		{unit, []float64{1}, &LengthMismatchError{"y", 2, 1}},
		{unit, []float64{nan, 0}, &NotFiniteError{"y", 0}},
	} {
		_, err := NewLinear(tc.x, tc.y, ExtrapolateError)
		equal(t, err, tc.want)
	}
	c := must(NewLinear([]float32{0, 1, 2}, []float32{0, 2, 0}, ExtrapolateError))
	equal(t, must(c.Derivative(1)), float32(-2))
	equal(t, must(c.Value(2)), float32(0))
	_, err := c.Value(2.5)
	equal(t, err, &OutsideGridError{})
	equal(t, must(c.Integral(2, 0)), float32(-2))
	for _, tc := range []struct {
		a, b float32
		want error
	}{
		{-1, float32(nan), &OutsideGridError{}},
		{float32(nan), 0, &InvalidInputError{"a", "must be finite"}},
		{0, float32(nan), &InvalidInputError{"b", "must be finite"}},
		{0, 3, &OutsideGridError{}},
	} {
		_, err := c.Integral(tc.a, tc.b)
		equal(t, err, tc.want)
	}
	_, err = c.Eval(float32(nan))
	equal(t, err, &InvalidInputError{"t", "must be finite"})
	equal(t, must(c.Integral(0.5, 0.5)), float32(0))
}

func TestLinearOverflow(t *testing.T) {
	c := must(NewLinear([]float64{0, math.SmallestNonzeroFloat64}, []float64{0, 1}, ExtrapolateEndPiece))
	for _, f := range []func(float64) (float64, error){c.Value, c.Derivative} {
		_, err := f(0)
		equal(t, err, &OutOfRangeError{"value"})
	}
	c = must(NewLinear([]float64{0, 1, 2}, []float64{math.MaxFloat64, math.MaxFloat64, math.MaxFloat64}, ExtrapolateEndPiece))
	_, err := c.Integral(0, 1)
	equal(t, err, &OutOfRangeError{"value"})
}
