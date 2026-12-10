package interp

import (
	"errors"
	"slices"
	"testing"

	"ricemath.com/interp/internal/fixture"
)

func precisionOf[T Float]() string {
	if is32[T]() {
		return "f32"
	}
	return "f64"
}

// freshRows reads the generated fresh cases of one kind and precision.
func freshRows[T Float](t testing.TB, kind string) []row {
	t.Helper()
	table := must(fixture.Parse(repoFile(t, "tests/sverif/generated/fresh_points.tsv")))
	return slices.DeleteFunc(tableRows(table), func(r row) bool {
		return r["kind"] != kind || r["type"] != precisionOf[T]()
	})
}

func freshEnd[T Float](r row, in replayInput[T]) EndCondition[T] {
	switch r["item"] {
	case "spline_natural":
		return Natural[T]()
	case "spline_clamped":
		return Clamped(in.extra[0], in.extra[1])
	case "spline_second":
		return SecondDerivative(in.extra[0], in.extra[1])
	}
	return NotAKnot[T]()
}

func freshSlopes[T Float](r row, in replayInput[T]) ([]T, error) {
	d, w := make([]T, len(in.x)), make([]T, 2*len(in.x))
	var err error
	switch r["item"] {
	case "hermite":
		return in.extra, nil
	case "spline_periodic":
		err = PeriodicSplineSlopes(in.x, in.y, w, d)
	case "pchip":
		err = PchipSlopes(in.x, in.y, d)
	case "akima":
		err = AkimaSlopes(in.x, in.y, d)
	case "makima":
		err = MakimaSlopes(in.x, in.y, d)
	default:
		err = CubicSplineSlopes(in.x, in.y, freshEnd(r, in), w, d)
	}
	return d, err
}

func freshGrid[T Float](r row, in replayInput[T]) ([]T, error) {
	if r["item"] == "bilinear" {
		v, e := Bilinear(in.x, in.y, in.z, in.p, in.ext)
		return v[:], e
	}
	s, w := make([]T, 3*len(in.x)*len(in.y)), make([]T, 3*max(len(in.x), len(in.y)))
	if e := BicubicSlopes(in.x, in.y, in.z, w, s); e != nil {
		return nil, e
	}
	v, e := Bicubic(in.x, in.y, in.z, s, in.p, in.ext)
	return v[:], e
}

func freshCompute[T Float](kind string, r row) ([]T, error) {
	in := input[T](r, 1, 1)
	if kind == "grid2d" {
		return freshGrid(r, in)
	}
	var d []T
	if r["item"] != "linear" {
		var err error
		if d, err = freshSlopes(r, in); err != nil || kind == "slopes" {
			return d, err
		}
	}
	var obj any
	var err error
	if r["item"] == "linear" {
		obj, err = NewLinear(in.x, in.y, in.ext)
	} else {
		obj, err = NewPiecewiseCubic(in.x, in.y, d, in.ext)
	}
	if err != nil {
		return nil, err
	}
	if kind == "integrals" {
		l, ok := obj.(interface{ Integral(T, T) (T, error) })
		if !ok {
			return nil, errors.New("curve has no Integral method")
		}
		v, e := l.Integral(in.a, in.b)
		return []T{v}, e
	}
	if l, ok := obj.(interface{ Eval(T) ([2]T, error) }); ok {
		v, e := l.Eval(in.t)
		return v[:], e
	}
	l, ok := obj.(interface{ Eval(T) ([3]T, error) })
	if !ok {
		return nil, errors.New("curve has no Eval method")
	}
	v, e := l.Eval(in.t)
	return v[:], e
}

func freshReplay[T Float](t *testing.T) {
	t.Helper()
	type cols struct{ values, scales []string }
	columns := map[string]cols{
		"points":    {[]string{"value", "d1", "d2"}, []string{"s0", "s1", "s2"}},
		"integrals": {[]string{"integral"}, []string{"scale"}},
		"grid2d":    {[]string{"value", "dx", "dy"}, []string{"s0", "sx", "sy"}},
		"slopes":    {[]string{"slopes"}, []string{"scale"}},
	}
	for kind, c := range columns {
		rs := freshRows[T](t, kind)
		if len(rs) == 0 {
			t.Fatalf("no fresh %s rows", kind)
		}
		worst, bad := 0.0, 0
		for _, r := range rs {
			got, err := freshCompute[T](kind, r)
			if code(err) != r["error"] {
				bad++
				t.Errorf("%s %s %s: error %v, want %s", kind, r["item"], r["case"], err, r["error"])
				continue
			}
			if err != nil {
				continue
			}
			for j, v := range got {
				col := min(j, len(c.values)-1)
				if r[c.values[col]] == "-" {
					continue
				}
				oracle := r.list(c.values[col])
				if !near(v, oracle[min(j, len(oracle)-1)], r.num("k"), r.num(c.scales[col]), &worst) {
					bad++
					t.Errorf("%s %s %s %s[%d]=%v, fixture %v", kind, r["item"], r["case"], c.values[col], j, v, oracle)
				}
			}
		}
		t.Logf("%s %s: %d rows, worst error/bound %.3f, %d failures", kind, precisionOf[T](), len(rs), worst, bad)
	}
}

func TestFreshReplayF64(t *testing.T) { freshReplay[float64](t) }
func TestFreshReplayF32(t *testing.T) { freshReplay[float32](t) }
