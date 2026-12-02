package interp

import (
	"math"
	"testing"
)

func endOf[T Float](item string, in replayInput[T]) EndCondition[T] {
	switch item {
	case "spline_natural":
		return Natural[T]()
	case "spline_clamped":
		return Clamped(in.extra[0], in.extra[1])
	case "spline_second":
		return SecondDerivative(in.extra[0], in.extra[1])
	}
	return NotAKnot[T]()
}

func splineSolve[T Float](item string, in replayInput[T]) ([]T, error) {
	d := make([]T, len(in.x))
	return d, CubicSplineSlopes(in.x, in.y, endOf(item, in), make([]T, len(in.x)), d)
}

// curveReplays replays slopes, points and integrals of one fixture item and checks the row counts.
func curveReplays[T Float](t *testing.T, item string, solve func(replayInput[T]) ([]T, error), want []int) {
	t.Helper()
	curve := func(in replayInput[T]) (PiecewiseCubic[T], error) {
		d, err := solve(in)
		if err != nil {
			return PiecewiseCubic[T]{}, err
		}
		return NewPiecewiseCubic(in.x, in.y, d, in.ext)
	}
	s := replaySlopes(t, item, solve)
	p := replayPoints(t, item, func(in replayInput[T]) ([3]T, error) {
		c, err := curve(in)
		if err != nil {
			return [3]T{}, err
		}
		return c.Eval(in.t)
	})
	r := replayIntegrals(t, item, func(in replayInput[T]) (T, error) {
		c, err := curve(in)
		if err != nil {
			return 0, err
		}
		return c.Integral(in.a, in.b)
	})
	equal(t, []int{s.rows, s.errorRows, p.rows, p.errorRows, r.rows, r.errorRows}, want)
	t.Logf("slopes: %+v; points: %+v; integrals: %+v", s, p, r)
}

func splineReplays[T Float](item string, srows, serr, irows, ierr int) func(*testing.T) {
	return func(t *testing.T) {
		pe := map[bool]int{false: 23, true: 36}[is32[T]()]
		curveReplays(t, item, func(in replayInput[T]) ([]T, error) { return splineSolve(item, in) },
			[]int{srows, serr, 204, pe, irows, ierr})
	}
}

func TestCubicSplineSlopesReplays(t *testing.T) {
	for _, tc := range []struct {
		item                             string
		rows, e64, e32, i32rows, i32errs int
	}{
		{"spline_not_a_knot", 17, 6, 7, 57, 12},
		{"spline_natural", 17, 6, 7, 56, 11},
		{"spline_clamped", 18, 7, 8, 56, 11},
		{"spline_second", 18, 7, 8, 56, 11},
	} {
		t.Run(tc.item+"/f64", splineReplays[float64](tc.item, tc.rows, tc.e64, 66, 11))
		t.Run(tc.item+"/f32", splineReplays[float32](tc.item, tc.rows, tc.e32, tc.i32rows, tc.i32errs))
	}
}

func TestEndConditionErrors(t *testing.T) {
	x, y := []float64{0, 1}, []float64{1, 2}
	nan := math.NaN()
	for _, tc := range []struct {
		end     EndCondition[float64]
		work, d int
		want    error
	}{
		{Natural[float64](), 0, 1, &LengthMismatchError{"d", 2, 1}},
		{Natural[float64](), 1, 2, &BufferTooShortError{"work", 2, 1}},
		{Clamped(nan, 0), 2, 2, &InvalidInputError{"end", "must be finite"}},
		{SecondDerivative(0, math.Inf(1)), 2, 2, &InvalidInputError{"end", "must be finite"}},
	} {
		equal(t, CubicSplineSlopes(x, y, tc.end, make([]float64, tc.work), make([]float64, tc.d)), tc.want)
	}
	equal(t, CubicSplineSlopes(x[:1], y[:1], Natural[float64](), nil, nil), &TooFewPointsError{"x", 1, 2})
	equal(t, CubicSplineSlopes([]float64{0, 0}, y, Natural[float64](), nil, nil), &NotIncreasingError{"x", 1})
	equal(t, CubicSplineSlopes(x, y[:1], Natural[float64](), nil, nil), &LengthMismatchError{"y", 2, 1})
	equal(t, CubicSplineSlopes([]float64{0, math.SmallestNonzeroFloat64}, x, Natural[float64](), make([]float64, 2), make([]float64, 2)), &OutOfRangeError{"d"})
}
