//go:build cgo

package interpcgo

import (
	"errors"
	"fmt"
	"math"
	"reflect"
	"strings"
	"sync"
	"testing"

	interp "github.com/ricemath/ricemath-interp-rust/go"
	"github.com/ricemath/ricemath-interp-rust/go/internal/fixture"
)

type row map[string]string

func rows(t testing.TB, file string) []row {
	t.Helper()
	table, err := fixture.Read("../../tests/fixtures/" + file + ".tsv")
	if err != nil {
		t.Fatal(err)
	}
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

func choose[T interp.Float, F any](a, b any) F {
	if small[T]() {
		return b.(F)
	}
	return a.(F)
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
		v, e := obj.(interface{ Integral(T, T) (T, error) }).Integral(number[T](r, "a"), number[T](r, "b"))
		return []T{v}, e
	}
	if l, ok := obj.(interface{ Eval(T) ([2]T, error) }); ok {
		v, e := l.Eval(number[T](r, "t"))
		return v[:], e
	}
	v, e := obj.(interface{ Eval(T) ([3]T, error) }).Eval(number[T](r, "t"))
	return v[:], e
}

func checkPrimitives[T interp.Float](t *testing.T, r row) {
	t.Helper()
	x, y := list[T](r, "x"), list[T](r, "y")
	grid := choose[T, func(string, []T, int) error](CheckGrid, CheckGridF32)
	values := choose[T, func(string, []T, int) error](CheckValues, CheckValuesF32)
	interval := choose[T, func([]T, T) int](FindInterval, FindIntervalF32)
	if !reflect.DeepEqual(grid("x", x, 2), interp.CheckGrid("x", x, 2)) || !reflect.DeepEqual(values("y", y, len(x)), interp.CheckValues("y", y, len(x))) || interval(x, number[T](r, "t")) != interp.FindInterval(x, number[T](r, "t")) {
		t.Errorf("grid primitives: %s", r["case"])
	}
}

func freshRows(t testing.TB, kind, precision string) []row {
	t.Helper()
	var out []row
	for _, r := range rows(t, "../sverif/generated/fresh_points") {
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
		for _, r := range rows(t, file+suffix) {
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
				if !reflect.DeepEqual(got, want[i]) {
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
func BenchmarkCheckGridGo(b *testing.B)      { benchmarkGrid(b, false) }
func BenchmarkCheckGridCgo(b *testing.B)     { benchmarkGrid(b, true) }
func BenchmarkBicubicSlopesGo(b *testing.B)  { benchmarkSlopes(b, false) }
func BenchmarkBicubicSlopesCgo(b *testing.B) { benchmarkSlopes(b, true) }
