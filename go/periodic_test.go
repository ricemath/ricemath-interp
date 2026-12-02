package interp

import (
	"errors"
	"math"
	"testing"
)

func periodicSolve64[T Float](x, y []T) ([]T, error) {
	d := make([]T, len(x))
	return d, PeriodicSplineSlopes(x, y, make([]T, 2*len(x)), d)
}

func periodicCurve[T Float](in replayInput[T]) (PiecewiseCubic[T], error) {
	d, err := periodicSolve64(in.x, in.y)
	if err != nil {
		return PiecewiseCubic[T]{}, err
	}
	return NewPiecewiseCubic(in.x, in.y, d, in.ext)
}

func periodicReplays[T Float](t *testing.T) {
	t.Helper()
	const item = "spline_periodic"
	s := replaySlopes(t, item, func(in replayInput[T]) ([]T, error) { return periodicSolve64(in.x, in.y) })
	p := replayPoints(t, item, func(in replayInput[T]) ([3]T, error) {
		c, err := periodicCurve(in)
		if err != nil {
			return [3]T{}, err
		}
		return c.Eval(in.t)
	})
	r := replayIntegrals(t, item, func(in replayInput[T]) (T, error) {
		c, err := periodicCurve(in)
		if err != nil {
			return 0, err
		}
		return c.Integral(in.a, in.b)
	})
	n := 42
	if is32[T]() {
		n = 37
	}
	equal(t, []int{s.rows, s.errorRows, p.rows, p.errorRows, r.rows, r.errorRows}, []int{14, 7, 120, 15, n, 7})
	t.Logf("slopes: %+v; points: %+v; integrals: %+v", s, p, r)
}

func TestPeriodicSplineSlopesReplays(t *testing.T) {
	t.Run("f64", periodicReplays[float64])
	t.Run("f32", periodicReplays[float32])
}

func periodicCase(name string) ([]float64, []float64) {
	for _, r := range rowsOf[float64]("slopes", "spline_periodic") {
		if r["case"] == name {
			return r.list("x"), r.list("y")
		}
	}
	panic("no case " + name)
}

func TestPeriodicSplineSlopesProperties(t *testing.T) {
	for _, name := range []string{"02-sine", "03-uneven"} {
		x, y := periodicCase(name)
		d := must(periodicSolve64(x, y))
		equal(t, d[len(x)-1], d[0])
		c := must(NewPiecewiseCubic(x, y, d, ExtrapolateError))
		left := must(c.Eval(x[0]))[2]
		right := must(c.Eval(x[len(x)-1]))[2]
		equal(t, math.Abs(left-right) <= math.Pow(2, -30)*math.Max(math.Abs(left), math.Abs(right)), true)
	}
	x, y := periodicCase("07-constant")
	for _, v := range must(periodicSolve64(x, y)) {
		equal(t, v, 0.0)
	}
	x, y = periodicCase("01-three-points")
	want := (y[1]-y[0])/(x[1]-x[0]) + (y[2]-y[1])/(x[2]-x[1])
	equal(t, must(periodicSolve64(x, y)), []float64{want, want, want})
}

func TestPeriodicSplineSlopesErrors(t *testing.T) {
	x, y := periodicCase("01-three-points")
	d := make([]float64, 3)
	equal(t, PeriodicSplineSlopes(x, y, make([]float64, 5), d), &BufferTooShortError{"work", 6, 5})
	for _, n := range []int{2, 4} {
		equal(t, PeriodicSplineSlopes(x, y, nil, make([]float64, n)), &LengthMismatchError{"d", 3, n})
	}
	equal(t, PeriodicSplineSlopes(x, y, make([]float64, 7), d), nil)
	bad := []float64{y[0], y[1], y[2] + 1}
	err := PeriodicSplineSlopes(x, bad, nil, nil)
	var invalid *InvalidInputError
	equal(t, errors.As(err, &invalid), true)
	equal(t, invalid.Name, "y")
	equal(t, errors.Is(err, ErrInvalidInput), true)
	equal(t, PeriodicSplineSlopes(x[:2], y[:2], nil, nil), &TooFewPointsError{"x", 2, 3})
	equal(t, PeriodicSplineSlopes([]float64{0, 1, 1}, y, nil, nil), &NotIncreasingError{"x", 2})
	equal(t, PeriodicSplineSlopes(x, y[:2], nil, nil), &LengthMismatchError{"y", 3, 2})
}
