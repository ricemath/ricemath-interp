//go:build cgo && ricemath_capi

package interpcgo

import (
	"errors"
	"fmt"
	"math"
	"reflect"
	"strings"
	"sync"
	"testing"

	interp "ricemath.com/interp"
	"ricemath.com/interp/internal/fixture"
)

type row map[string]string

func rows(t testing.TB, file string) []row {
	t.Helper()
	table, err := fixture.Read("../testdata/fixtures/" + file + ".tsv")
	if err != nil {
		t.Fatal(err)
	}
	return tableRows(table)
}

func tableRows(table *fixture.Table) []row {
	result := make([]row, len(table.Rows))
	for i, fields := range table.Rows {
		result[i] = row{}
		for j, v := range fields {
			result[i][table.Columns[j]] = v
		}
	}
	return result
}

func list[T interp.Float](r row, key string) []T {
	field := r[key]
	if field == "" {
		field = "-"
	}
	values, err := fixture.Floats(field, ",")
	if err != nil {
		panic(err)
	}
	out := make([]T, len(values))
	for i, v := range values {
		out[i] = T(v)
	}
	return out
}

func number[T interp.Float](r row, key string) T { return append(list[T](r, key), 0)[0] }

func errorCode(err error) string {
	if err == nil {
		return "-"
	}
	v := reflect.ValueOf(err).Elem()
	s := strings.TrimSuffix(v.Type().Name(), "Error")
	for _, name := range []string{"Name", "Index"} {
		if f := v.FieldByName(name); f.IsValid() {
			s += fmt.Sprint(":", f.Interface())
		}
	}
	return s
}

func end[T interp.Float](r row) interp.EndCondition[T] {
	e := list[T](r, "extra")
	switch r["item"] {
	case "spline_natural":
		return interp.Natural[T]()
	case "spline_clamped":
		return interp.Clamped(e[0], e[1])
	case "spline_second":
		return interp.SecondDerivative(e[0], e[1])
	}
	return interp.NotAKnot[T]()
}

// sameError reports whether two errors are both nil, or have the same dynamic type and message.
func sameError(a, b error) bool {
	if a == nil || b == nil {
		return a == nil && b == nil
	}
	return reflect.TypeOf(a) == reflect.TypeOf(b) && a.Error() == b.Error()
}

func choose[T interp.Float, F any](a, b any) F {
	pick := a
	if small[T]() {
		pick = b
	}
	f, ok := pick.(F)
	if !ok {
		panic(fmt.Sprintf("choose: %T is not the requested function type", pick))
	}
	return f
}

func publicSlope[T interp.Float](op int, x, y []T, e interp.EndCondition[T], w, d []T) error {
	switch op {
	case 0:
		return choose[T, func([]T, []T, interp.EndCondition[T], []T, []T) error](CubicSplineSlopes, CubicSplineSlopesF32)(x, y, e, w, d)
	case 1:
		return choose[T, func([]T, []T, []T, []T) error](PeriodicSplineSlopes, PeriodicSplineSlopesF32)(x, y, w, d)
	default:
		f := []func([]T, []T, []T) error{choose[T, func([]T, []T, []T) error](PchipSlopes, PchipSlopesF32), choose[T, func([]T, []T, []T) error](AkimaSlopes, AkimaSlopesF32), choose[T, func([]T, []T, []T) error](MakimaSlopes, MakimaSlopesF32)}
		return f[op-2](x, y, d)
	}
}

func solve[T interp.Float](r row, c bool, x, y []T) ([]T, error) {
	d := make([]T, len(x))
	w := make([]T, 2*len(x))
	op := 0
	switch r["item"] {
	case "hermite":
		return list[T](r, "extra"), nil
	case "spline_periodic":
		op = 1
	case "pchip":
		op = 2
	case "akima":
		op = 3
	case "makima":
		op = 4
	}
	if c {
		return d, publicSlope(op, x, y, end[T](r), w, d)
	}
	return d, goSlope(op, x, y, end[T](r), w, d)
}

func replayGrid[T interp.Float](r row, c bool, x, y []T, ext interp.Extrapolate) ([]T, error) {
	z := list[T](r, "z")
	p := [2]T{number[T](r, "px"), number[T](r, "py")}
	bilinear, bicubic, slopes := interp.Bilinear[T], interp.Bicubic[T], interp.BicubicSlopes[T]
	if c {
		bilinear = choose[T, func([]T, []T, []T, [2]T, interp.Extrapolate) ([3]T, error)](Bilinear, BilinearF32)
		bicubic = choose[T, func([]T, []T, []T, []T, [2]T, interp.Extrapolate) ([3]T, error)](Bicubic, BicubicF32)
		slopes = choose[T, func([]T, []T, []T, []T, []T) error](BicubicSlopes, BicubicSlopesF32)
	}
	if r["item"] == "bilinear" {
		v, e := bilinear(x, y, z, p, ext)
		return v[:], e
	}
	s, w := make([]T, 3*len(x)*len(y)), make([]T, 3*max(len(x), len(y)))
	if e := slopes(x, y, z, w, s); e != nil {
		return nil, e
	}
	v, e := bicubic(x, y, z, s, p, ext)
	return v[:], e
}

func replayRow[T interp.Float](r row, file string, c bool) ([]T, error) {
	x, y := list[T](r, "x"), list[T](r, "y")
	ext := interp.ExtrapolateEndPiece
	if r["ext"] == "error" {
		ext = interp.ExtrapolateError
	}
	if file == "grid2d" {
		return replayGrid(r, c, x, y, ext)
	}
	var d []T
	if r["item"] != "linear" {
		var err error
		d, err = solve[T](r, c, x, y)
		if err != nil {
			return nil, err
		}
		if file == "slopes" {
			return d, nil
		}
	}
	return replayCurve(r, file, c, x, y, d, ext)
}

func replayCurve[T interp.Float](r row, file string, c bool, x, y, d []T, ext interp.Extrapolate) ([]T, error) {
	var obj any
	var err error
	switch {
	case c && r["item"] == "linear":
		obj, err = choose[T, func([]T, []T, interp.Extrapolate) (linear[T], error)](NewLinear, NewLinearF32)(x, y, ext)
	case c:
		obj, err = choose[T, func([]T, []T, []T, interp.Extrapolate) (cubic[T], error)](NewPiecewiseCubic, NewPiecewiseCubicF32)(x, y, d, ext)
	case r["item"] == "linear":
		obj, err = interp.NewLinear(x, y, ext)
	default:
		obj, err = interp.NewPiecewiseCubic(x, y, d, ext)
	}
	if err != nil {
		return nil, err
	}
	if file == "integrals" {
		l, ok := obj.(interface{ Integral(T, T) (T, error) })
		if !ok {
			return nil, errors.New("curve has no Integral method")
		}
		v, e := l.Integral(number[T](r, "a"), number[T](r, "b"))
		return []T{v}, e
	}
	if l, ok := obj.(interface{ Eval(T) ([2]T, error) }); ok {
		v, e := l.Eval(number[T](r, "t"))
		return v[:], e
	}
	l, ok := obj.(interface{ Eval(T) ([3]T, error) })
	if !ok {
		return nil, errors.New("curve has no Eval method")
	}
	v, e := l.Eval(number[T](r, "t"))
	return v[:], e
}

func checkPrimitives[T interp.Float](t *testing.T, r row) {
	t.Helper()
	x, y := list[T](r, "x"), list[T](r, "y")
	grid := choose[T, func(string, []T, int) error](CheckGrid, CheckGridF32)
	values := choose[T, func(string, []T, int) error](CheckValues, CheckValuesF32)
	interval := choose[T, func([]T, T) int](FindInterval, FindIntervalF32)
	if !sameError(grid("x", x, 2), interp.CheckGrid("x", x, 2)) || !sameError(values("y", y, len(x)), interp.CheckValues("y", y, len(x))) || interval(x, number[T](r, "t")) != interp.FindInterval(x, number[T](r, "t")) {
		t.Errorf("grid primitives: %s", r["case"])
	}
}

func freshRows(t testing.TB, kind, precision string) []row {
	t.Helper()
	var out []row
	table, err := fixture.Parse(repoFile(t, "tests/sverif/generated/fresh_points.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	for _, r := range tableRows(table) {
		if r["kind"] == kind && r["type"] == precision {
			out = append(out, r)
		}
	}
	if len(out) == 0 {
		t.Fatalf("no fresh %s rows of type %s", kind, precision)
	}
	return out
}

func agreement[T interp.Float](t *testing.T, suffix string, eps float64) {
	t.Helper()
	agree[T](t, suffix, eps, func(file string) []row { return rows(t, file+suffix) })
}

func agree[T interp.Float](t *testing.T, suffix string, eps float64, load func(string) []row) {
	t.Helper()
	equal, total := 0, 0
	for _, file := range []string{"points", "slopes", "integrals", "grid2d"} {
		for _, r := range load(file) {
			if file == "points" {
				checkPrimitives[T](t, r)
			}
			a, ea := replayRow[T](r, file, true)
			b, eb := replayRow[T](r, file, false)
			if errorCode(ea) != r["error"] || errorCode(eb) != r["error"] {
				t.Errorf("%s %s %s: errors %v / %v want %s", file, r["item"], r["case"], ea, eb, r["error"])
				continue
			}
			if ea != nil {
				continue
			}
			values, scales := []string{"value", "d1", "d2"}, []string{"s0", "s1", "s2"}
			switch file {
			case "integrals":
				values, scales = []string{"integral"}, []string{"scale"}
			case "grid2d":
				values, scales = []string{"value", "dx", "dy"}, []string{"s0", "sx", "sy"}
			case "slopes":
				values, scales = []string{"slopes"}, []string{"scale"}
			}
			same := true
			for j, v := range a {
				column := min(j, len(values)-1)
				oracle := list[float64](r, values[column])
				want := float64(oracle[min(j, len(oracle)-1)])
				bound := number[float64](r, "k") * eps * number[float64](r, scales[column])
				av, bv := float64(v), float64(b[j])
				if math.IsNaN(av) || math.IsInf(av, 0) || math.Abs(av-want) > bound || math.Abs(bv-want) > bound || math.Abs(av-bv) > 2*bound {
					t.Errorf("%s %s %s [%d]: %g / %g want %g bound %g", file, r["item"], r["case"], j, av, bv, want, bound)
				}
				same = same && math.Float64bits(av) == math.Float64bits(bv)
			}
			total++
			if same {
				equal++
			}
		}
	}
	t.Logf("%s equal-bit rows %d/%d", suffix, equal, total)
}

func TestAgreement(t *testing.T) {
	agreement[float64](t, "", 0x1p-52)
	agreement[float32](t, "_f32", 0x1p-23)
}

// TestFreshAgreement replays every generated fresh case in both precisions through the cgo and pure Go paths.
func TestFreshAgreement(t *testing.T) {
	agree[float64](t, "fresh f64", 0x1p-52, func(file string) []row { return freshRows(t, file, "f64") })
	agree[float32](t, "fresh f32", 0x1p-23, func(file string) []row { return freshRows(t, file, "f32") })
}

func TestConcurrentErrors(t *testing.T) {
	x, y := []float64{0, 1}, []float64{2, 3}
	point := func(q float64) error {
		c, e := NewLinear(x, y, interp.ExtrapolateError)
		if e != nil {
			return e
		}
		v, e := c.Eval(q)
		if e == nil && v[0] != 2+q {
			t.Errorf("value %v at %v", v, q)
		}
		return e
	}
	calls := []func() error{
		func() error { return CheckGrid("axis", nil, 2) },
		func() error { return CheckGrid("axis", []float64{0, 0}, 2) },
		func() error { return CheckValues("values", []float64{math.NaN()}, 1) },
		func() error { return CheckValues("values", nil, 2) },
		func() error { return CubicSplineSlopes(x, y, interp.Natural[float64](), nil, make([]float64, 2)) },
		func() error { return point(math.NaN()) }, func() error { return point(2) }, func() error { return point(0.5) },
	}
	want := []error{interp.CheckGrid[float64]("axis", nil, 2), interp.CheckGrid("axis", []float64{0, 0}, 2), interp.CheckValues("values", []float64{math.NaN()}, 1), interp.CheckValues[float64]("values", nil, 2), interp.CubicSplineSlopes(x, y, interp.Natural[float64](), nil, make([]float64, 2)), &interp.InvalidInputError{Name: "t", Reason: "must be finite"}, &interp.OutsideGridError{}, nil}
	var wg sync.WaitGroup
	for i := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for range 20 {
				got := calls[i]()
				if !sameError(got, want[i]) {
					t.Errorf("%d: %v / %v", i, got, want[i])
				}
				if want[i] != nil {
					probe := reflect.New(reflect.TypeOf(want[i]))
					if !errors.As(got, probe.Interface()) {
						t.Errorf("typed error: %v", got)
					}
				}
			}
		}()
	}
	wg.Wait()
}

func benchmarkGrid(b *testing.B, c bool) {
	r := rows(b, "points")[0]
	x := list[float64](r, "x")
	f := interp.CheckGrid[float64]
	if c {
		f = CheckGrid
	}
	b.ResetTimer()
	for range b.N {
		err := f("x", x, 2)
		if err != nil {
			b.Fatal(err)
		}
	}
}

func benchmarkSlopes(b *testing.B, c bool) {
	var r row
	for _, v := range rows(b, "grid2d") {
		if v["item"] == "bicubic" && v["error"] == "-" {
			r = v
			break
		}
	}
	x, y, z := list[float64](r, "x"), list[float64](r, "y"), list[float64](r, "z")
	w, s := make([]float64, 3*max(len(x), len(y))), make([]float64, 3*len(x)*len(y))
	f := interp.BicubicSlopes[float64]
	if c {
		f = BicubicSlopes
	}
	b.ResetTimer()
	for range b.N {
		err := f(x, y, z, w, s)
		if err != nil {
			b.Fatal(err)
		}
	}
}

// kindName maps a returned error to the C kind name of rm_interp_status_name:
// a Go error type FooBarError becomes foo_bar.
func kindName(err error) string {
	if err == nil {
		return "ok"
	}
	v := reflect.ValueOf(err)
	if v.Kind() != reflect.Pointer || !strings.HasSuffix(v.Elem().Type().Name(), "Error") {
		return "untyped: " + err.Error()
	}
	var b strings.Builder
	for i, r := range strings.TrimSuffix(v.Elem().Type().Name(), "Error") {
		if r >= 'A' && r <= 'Z' {
			if i > 0 {
				b.WriteByte('_')
			}
			r += 'a' - 'A'
		}
		b.WriteRune(r)
	}
	return b.String()
}

// probe calls f, turns a panic into a test failure (a crash is a finding) and
// checks the C kind name of the returned status.
func probe(t *testing.T, label, want string, f func() error) {
	t.Helper()
	var err error
	func() {
		defer func() {
			if r := recover(); r != nil {
				t.Errorf("%s: panic %v", label, r)
			}
		}()
		err = f()
	}()
	if got := kindName(err); got != want {
		t.Errorf("%s: kind %q, want %q (error %v)", label, got, want, err)
	}
}

func lengthProbes[T interp.Float](t *testing.T) {
	// A nil slice and an empty slice both have length 0. Go cannot pass an
	// absent buffer with a non-zero length, and the binding passes a live dummy
	// pointer for both, so the C null_pointer status cannot be reached from Go.
	// The nil rows prove that a nil slice behaves as an empty one.
	slopes := map[string]func(x, y, w, d []T) error{
		"cubic":    func(x, y, w, d []T) error { return slope(0, x, y, interp.NotAKnot[T](), w, d) },
		"periodic": func(x, y, w, d []T) error { return slope(1, x, y, interp.NotAKnot[T](), w, d) },
		"pchip":    func(x, y, w, d []T) error { return slope(2, x, y, interp.NotAKnot[T](), w, d) },
		"akima":    func(x, y, w, d []T) error { return slope(3, x, y, interp.NotAKnot[T](), w, d) },
		"makima":   func(x, y, w, d []T) error { return slope(4, x, y, interp.NotAKnot[T](), w, d) },
	}
	x, y := []T{0, 1, 2, 3, 4}, []T{1, 2, 0, 2, 1}
	for name, f := range slopes {
		probe(t, name+" empty grid", "too_few_points", func() error { return f([]T{}, []T{}, []T{}, []T{}) })
		probe(t, name+" nil grid", "too_few_points", func() error { return f(nil, nil, nil, nil) })
		probe(t, name+" empty output", "length_mismatch", func() error { return f(x, y, make([]T, 10), []T{}) })
		probe(t, name+" nil output", "length_mismatch", func() error { return f(x, y, make([]T, 10), nil) })
		probe(t, name+" short y", "length_mismatch", func() error { return f(x, y[:4], make([]T, 10), make([]T, 5)) })
		probe(t, name+" long output", "length_mismatch", func() error { return f(x, y, make([]T, 10), make([]T, 6)) })
	}
	for _, name := range []string{"cubic", "periodic"} {
		probe(t, name+" empty work", "buffer_too_short", func() error { return slopes[name](x, y, []T{}, make([]T, 5)) })
	}
	d := make([]T, 5)
	curves := map[string]func(x, y, d []T) error{
		"linear value": func(x, y, d []T) error {
			_, e := curveCall(x, y, d, interp.ExtrapolateError, 0.5, 0, false, false)
			return e
		},
		"linear integral": func(x, y, d []T) error {
			_, e := curveCall(x, y, d, interp.ExtrapolateError, 0.5, 1, true, false)
			return e
		},
		"cubic value": func(x, y, d []T) error {
			_, e := curveCall(x, y, d, interp.ExtrapolateError, 0.5, 0, false, true)
			return e
		},
		"cubic integral": func(x, y, d []T) error {
			_, e := curveCall(x, y, d, interp.ExtrapolateError, 0.5, 1, true, true)
			return e
		},
	}
	for name, f := range curves {
		probe(t, name+" empty grid", "too_few_points", func() error { return f([]T{}, []T{}, []T{}) })
		probe(t, name+" nil grid", "too_few_points", func() error { return f(nil, nil, nil) })
		probe(t, name+" short y", "length_mismatch", func() error { return f(x, y[:3], d) })
	}
	for _, name := range []string{"cubic value", "cubic integral"} {
		probe(t, name+" empty slopes", "length_mismatch", func() error { return curves[name](x, y, []T{}) })
		probe(t, name+" nil slopes", "length_mismatch", func() error { return curves[name](x, y, nil) })
	}
	gx, gy, z := []T{0, 1}, []T{0, 2}, []T{2, 8, 1, 7}
	grids := map[string]func(x, y, z, s, w, d []T) error{
		"bilinear": func(x, y, z, s, w, d []T) error {
			_, e := grid(0, x, y, z, s, w, d, [2]T{0.5, 1}, interp.ExtrapolateError)
			return e
		},
		"bicubic slopes": func(x, y, z, s, w, d []T) error {
			_, e := grid(1, x, y, z, s, w, d, [2]T{0.5, 1}, interp.ExtrapolateError)
			return e
		},
		"bicubic": func(x, y, z, s, w, d []T) error {
			_, e := grid(2, x, y, z, s, w, d, [2]T{0.5, 1}, interp.ExtrapolateError)
			return e
		},
	}
	w, s := make([]T, 6), make([]T, 12)
	for name, f := range grids {
		probe(t, name+" empty grid", "too_few_points", func() error { return f([]T{}, []T{}, []T{}, []T{}, w, []T{}) })
		probe(t, name+" nil grid", "too_few_points", func() error { return f(nil, nil, nil, nil, w, nil) })
		probe(t, name+" short z", "length_mismatch", func() error { return f(gx, gy, z[:3], s, w, s) })
	}
	probe(t, "bicubic slopes empty output", "length_mismatch", func() error { return grids["bicubic slopes"](gx, gy, z, nil, w, []T{}) })
	probe(t, "bicubic slopes empty work", "buffer_too_short", func() error { return grids["bicubic slopes"](gx, gy, z, nil, []T{}, s) })
	probe(t, "bicubic empty slopes", "length_mismatch", func() error { return grids["bicubic"](gx, gy, z, []T{}, w, nil) })
	probe(t, "check grid empty", "too_few_points", func() error { return checkGrid("x", []T{}, 2) })
	probe(t, "check values short", "length_mismatch", func() error { return checkValues("v", []T{}, 2) })
	// The binding still works after the probes.
	probe(t, "valid pchip after probes", "ok", func() error { return slope(2, x, y, interp.NotAKnot[T](), nil, make([]T, 5)) })
}

func TestNullAndLengthStatus(t *testing.T) {
	t.Run("f64", lengthProbes[float64])
	t.Run("f32", lengthProbes[float32])
}

func BenchmarkCheckGridGo(b *testing.B)      { benchmarkGrid(b, false) }
func BenchmarkCheckGridCgo(b *testing.B)     { benchmarkGrid(b, true) }
func BenchmarkBicubicSlopesGo(b *testing.B)  { benchmarkSlopes(b, false) }
func BenchmarkBicubicSlopesCgo(b *testing.B) { benchmarkSlopes(b, true) }
