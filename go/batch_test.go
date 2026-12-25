package interp

import (
	"math"
	"slices"
	"testing"
)

// valuesSortedReplay checks the batch against the fixture values at the tolerance of the
// Rust test, and against the scalar Value bits.
func valuesSortedReplay[T Float](t *testing.T, item string, cubic bool) {
	t.Helper()
	cases := map[string][]row{}
	for _, r := range rowsOf[T]("points", item) {
		if r["ext"] == "end" && r["error"] == "-" {
			cases[r["case"]] = append(cases[r["case"]], r)
		}
	}
	if len(cases) == 0 {
		t.Fatalf("no rows of %s", item)
	}
	for name, rows := range cases {
		slices.SortFunc(rows, func(a, b row) int {
			switch {
			case a.num("t") < b.num("t"):
				return -1
			case a.num("t") > b.num("t"):
				return 1
			}
			return 0
		})
		in := input[T](rows[0], 1, 1)
		pts := make([]T, len(rows))
		for i, r := range rows {
			pts[i] = input[T](r, 1, 1).t
		}
		out := make([]T, len(pts))
		var scalar func(T) (T, error)
		if cubic {
			c := must(NewPiecewiseCubic(in.x, in.y, in.extra, in.ext))
			equal(t, CubicValuesSorted(c, pts, out), error(nil))
			scalar = c.Value
		} else {
			c := must(NewLinear(in.x, in.y, in.ext))
			equal(t, LinearValuesSorted(c, pts, out), error(nil))
			scalar = c.Value
		}
		for i, r := range rows {
			want := must(scalar(pts[i]))
			if math.Float64bits(float64(out[i])) != math.Float64bits(float64(want)) {
				t.Errorf("%s %s: batch %v, scalar %v", item, name, out[i], want)
			}
			var worst float64
			if !near(out[i], r.num("value"), r.num("k"), r.num("s0"), &worst) {
				t.Errorf("%s %s: value %v, fixture %v", item, name, out[i], r["value"])
			}
		}
	}
}

func TestLinearValuesSortedReplay(t *testing.T) {
	t.Run("f64", func(t *testing.T) { valuesSortedReplay[float64](t, "linear", false) })
	t.Run("f32", func(t *testing.T) { valuesSortedReplay[float32](t, "linear", false) })
}

func TestCubicValuesSortedReplay(t *testing.T) {
	t.Run("f64", func(t *testing.T) { valuesSortedReplay[float64](t, "hermite", true) })
	t.Run("f32", func(t *testing.T) { valuesSortedReplay[float32](t, "hermite", true) })
}

func TestValuesSortedInvalidInput(t *testing.T) {
	x, y, d := []float64{0, 1, 2}, []float64{0, 1, 0}, []float64{1, 0, -1}
	line := must(NewLinear(x, y, ExtrapolateError))
	curve := must(NewPiecewiseCubic(x, y, d, ExtrapolateError))
	run := func(pts []float64, n int) []string {
		r := make([]string, 0, 2)
		for _, f := range []func([]float64, []float64) error{
			func(t, o []float64) error { return LinearValuesSorted(line, t, o) },
			func(t, o []float64) error { return CubicValuesSorted(curve, t, o) },
		} {
			r = append(r, code(f(pts, make([]float64, n))))
		}
		return r
	}
	equal(t, run([]float64{0, 1}, 1), []string{"LengthMismatch:out", "LengthMismatch:out"})
	equal(t, run([]float64{1, 0.5}, 2), []string{"InvalidInput:t", "InvalidInput:t"})
	equal(t, run([]float64{0, math.NaN()}, 2), []string{"InvalidInput:t", "InvalidInput:t"})
	equal(t, run([]float64{0, 3}, 2), []string{"OutsideGrid", "OutsideGrid"})
	equal(t, run(nil, 0), []string{"-", "-"})
}
