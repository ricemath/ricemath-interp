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

func splineCurve[T Float](item string, in replayInput[T]) (PiecewiseCubic[T], error) {
	d, err := splineSolve(item, in)
	if err != nil {
		return PiecewiseCubic[T]{}, err
	}
	return NewPiecewiseCubic(in.x, in.y, d, in.ext)
}

func splineReplays[T Float](item string, srows, serr, irows, ierr int) func(*testing.T) {
	return func(t *testing.T) {
		s := replaySlopes(t, item, func(in replayInput[T]) ([]T, error) { return splineSolve(item, in) })
		p := replayPoints(t, item, func(in replayInput[T]) ([3]T, error) {
			c, err := splineCurve(item, in)
			if err != nil {
				return [3]T{}, err
			}
			return c.Eval(in.t)
		})
		r := replayIntegrals(t, item, func(in replayInput[T]) (T, error) {
			c, err := splineCurve(item, in)
			if err != nil {
				return 0, err
			}
			return c.Integral(in.a, in.b)
		})
		pe := 23
		if is32[T]() {
			pe = 36
		}
		equal(t, []int{s.rows, s.errorRows, p.rows, p.errorRows, r.rows, r.errorRows}, []int{srows, serr, 204, pe, irows, ierr})
		t.Logf("slopes: %+v; points: %+v; integrals: %+v", s, p, r)
	}
}

func TestCubicSplineSlopesReplays(t *testing.T) {
	for _, tc := range []struct {
		item                 string
		rows, e64, e32       int
		i32rows, i32errs     int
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

func TestCubicSplineSlopesPolynomial(t *testing.T) {
	p := func(t float64) float64 { return 1 - t + t*t/2 + t*t*t/4 }
	dp := func(t float64) float64 { return -1 + t + 0.75*t*t }
	ddp := func(t float64) float64 { return 1 + 1.5*t }
	x := []float64{-1, -0.5, 0, 0.25, 1, 2}
	y := make([]float64, len(x))
	for i, v := range x {
		y[i] = p(v)
	}
	tol := 64 * 0x1p-52 * 4
	for _, end := range []EndCondition[float64]{NotAKnot[float64](), Clamped(dp(x[0]), dp(x[5])), SecondDerivative(ddp(x[0]), ddp(x[5]))} {
		d := make([]float64, 6)
		equal(t, CubicSplineSlopes(x, y, end, make([]float64, 6), d), nil)
		for i, v := range x {
			equal(t, math.Abs(d[i]-dp(v)) <= tol, true)
		}
		c := must(NewPiecewiseCubic(x, y, d, ExtrapolateError))
		for k := 0; k <= 32; k++ {
			q := -1 + 3*float64(k)/32
			equal(t, math.Abs(must(c.Value(q))-p(q)) <= tol, true)
		}
	}
}

func TestCubicSplineSlopesContinuity(t *testing.T) {
	for _, item := range []string{"spline_not_a_knot", "spline_natural", "spline_clamped", "spline_second"} {
		var in replayInput[float64]
		for _, r := range rowsOf[float64]("slopes", item) {
			if r["case"][:3] == "04-" {
				in = input[float64](r, 1, 1)
				break
			}
		}
		d := must(splineSolve(item, in))
		n := len(in.x)
		pieces := make([]PiecewiseCubic[float64], n-1)
		for i := range pieces {
			pieces[i] = must(NewPiecewiseCubic(in.x[i:i+2], in.y[i:i+2], d[i:i+2], ExtrapolateError))
		}
		for i := 1; i < n-1; i++ {
			l, r := must(pieces[i-1].Eval(in.x[i]))[2], must(pieces[i].Eval(in.x[i]))[2]
			equal(t, math.Abs(l-r) <= math.Pow(2, -30)*math.Max(math.Abs(l), math.Abs(r)), true)
		}
		if item == "spline_natural" {
			minH, big := math.Inf(1), 0.0
			for i := 1; i < n; i++ {
				minH = math.Min(minH, in.x[i]-in.x[i-1])
			}
			for _, v := range d {
				big = math.Max(big, math.Abs(v))
			}
			for k, q := range []float64{in.x[0], in.x[n-1]} {
				piece := pieces[k*(n-2)]
				equal(t, math.Abs(must(piece.Eval(q))[2]) <= math.Pow(2, -40)*big/minH, true)
			}
		}
	}
}

func TestEndConditionErrors(t *testing.T) {
	x, y := []float64{0, 1}, []float64{1, 2}
	nan := math.NaN()
	for _, tc := range []struct {
		end        EndCondition[float64]
		work, d    int
		want       error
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
