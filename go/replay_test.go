package interp

import (
	"errors"
	"fmt"
	"math"
	"strings"

	"github.com/ricemath/ricemath-interp-rust/go/internal/fixture"
)

type (
	replayTB interface {
		Helper()
		Errorf(string, ...any)
	}
	report struct {
		rows, errorRows int
		maxRatio        float64
	}
	row                  map[string]string
	replayInput[T Float] struct {
		x, y, z, extra []T
		ext            Extrapolate
		t, a, b        T
		p              [2]T
	}
	column struct {
		value, scale string
		power        int
	}
)

func fileOf[T Float](base string) string {
	if is32[T]() {
		return base + "_f32.tsv"
	}
	return base + ".tsv"
}

func readRows(name string) []row {
	t, err := fixture.Read("../tests/fixtures/" + name)
	if err != nil {
		panic(err)
	}
	if len(t.Columns) < 3 || t.Columns[0] != "item" || t.Columns[1] != "case" || t.Columns[len(t.Columns)-1] != "k" {
		panic("bad fixture header")
	}
	rows := make([]row, len(t.Rows))
	for i, fields := range t.Rows {
		rows[i] = make(row, len(fields))
		for j, v := range fields {
			rows[i][t.Columns[j]] = v
		}
	}
	return rows
}

func rowsOf[T Float](base, item string) []row {
	var rows []row
	for _, r := range readRows(fileOf[T](base)) {
		if r["item"] == item {
			rows = append(rows, r)
		}
	}
	return rows
}

func asError[E error](err error) E {
	var e E
	_ = errors.As(err, &e)
	return e
}

func code(err error) string {
	switch {
	case err == nil:
		return "-"
	case errors.Is(err, ErrTooFewPoints):
		return "TooFewPoints:" + asError[*TooFewPointsError](err).Name
	case errors.Is(err, ErrNotIncreasing):
		e := asError[*NotIncreasingError](err)
		return fmt.Sprintf("NotIncreasing:%s:%d", e.Name, e.Index)
	case errors.Is(err, ErrNotFinite):
		e := asError[*NotFiniteError](err)
		return fmt.Sprintf("NotFinite:%s:%d", e.Name, e.Index)
	case errors.Is(err, ErrLengthMismatch):
		return "LengthMismatch:" + asError[*LengthMismatchError](err).Name
	case errors.Is(err, ErrBufferTooShort):
		return "BufferTooShort:" + asError[*BufferTooShortError](err).Name
	case errors.Is(err, ErrInvalidInput):
		return "InvalidInput:" + asError[*InvalidInputError](err).Name
	case errors.Is(err, ErrOutsideGrid):
		return "OutsideGrid"
	case errors.Is(err, ErrOutOfRange):
		return "OutOfRange:" + asError[*OutOfRangeError](err).Name
	default:
		return fmt.Sprint(err)
	}
}

func (r row) num(c string) float64 {
	v, ok, err := fixture.Float(r[c])
	if err != nil || !ok {
		panic("bad fixture number: " + r[c])
	}
	return v
}

func (r row) list(c string) []float64 {
	v, err := fixture.Floats(r[c], ",")
	if err != nil {
		panic(err)
	}
	return v
}

func input[T Float](r row, vs, ps float64) replayInput[T] {
	list := func(c string, f float64) []T {
		if _, ok := r[c]; !ok {
			return nil
		}
		v := r.list(c)
		out := make([]T, len(v))
		for i, x := range v {
			out[i] = fromF64[T](x * f)
		}
		return out
	}
	one := func(c string) T {
		if _, ok := r[c]; ok {
			return fromF64[T](r.num(c) * ps)
		}
		return 0
	}
	ef, yf := vs, vs
	if r["item"] == "spline_second" {
		ef = vs / (ps * ps)
	}
	if r["item"] == "hermite" || r["item"] == "spline_clamped" {
		ef = vs / ps
	}
	if _, ok := r["z"]; ok {
		yf = ps
	}
	ext := ExtrapolateEndPiece
	if r["ext"] == "error" {
		ext = ExtrapolateError
	}
	return replayInput[T]{list("x", ps), list("y", yf), list("z", vs), list("extra", ef), ext, one("t"), one("a"), one("b"), [2]T{one("px"), one("py")}}
}

// near uses the Rust bound k*epsilon*scale and records |got-oracle|/bound.
func near[T Float](v T, o, k, scale float64, worst *float64) bool {
	bound, e := k*float64(epsilon[T]())*scale, math.Abs(float64(v)-o)
	ratio := math.Inf(1)
	if bound > 0 {
		ratio = e / bound
	} else if e == 0 {
		ratio = 0
	}
	if ratio > *worst {
		*worst = ratio
	}
	return isFinite(v) && e <= bound
}

// scaledOK is route P: 4*epsilon*scale*max(factor,1), without widening.
func scaledOK[T Float](scaled, base T, factor, scale float64) bool {
	return math.Abs(float64(scaled)-float64(base)*factor) <= 4*float64(epsilon[T]())*scale*math.Max(factor, 1)
}

// replay collects every failure and reports once, including an absent item.
// Slopes require matching lengths; '-' point columns are not compared.
func replay[T Float](t replayTB, base, item string, cols []column, f func(replayInput[T]) ([]T, error)) report {
	t.Helper()
	rp := report{}
	failed := make([]string, 0)
	for _, r := range rowsOf[T](base, item) {
		rp.rows++
		got, err := f(input[T](r, 1, 1))
		if r["error"] != "-" {
			rp.errorRows++
			if code(err) != r["error"] {
				failed = append(failed, fmt.Sprintf("%s: want %s, got %v", r["case"], r["error"], err))
			}
			continue
		}
		active := cols
		if base == "slopes" {
			active = make([]column, len(r.list("slopes")))
			for j := range active {
				active[j] = column{"slopes", "scale", -1}
			}
		}
		if err != nil || len(got) != len(active) {
			failed = append(failed, fmt.Sprintf("%s: wrong result %v, %v", r["case"], got, err))
			continue
		}
		byY, ey := f(input[T](r, 2, 1))
		byX, ex := f(input[T](r, 1, 2))
		for j, c := range active {
			if r[c.value] == "-" {
				continue
			}
			o := 0.0
			if base == "slopes" {
				o = r.list("slopes")[j]
			} else {
				o = r.num(c.value)
			}
			scale := r.num(c.scale)
			if !near(got[j], o, r.num("k"), scale, &rp.maxRatio) {
				failed = append(failed, fmt.Sprintf("%s: %s[%d]=%v, fixture %v", r["case"], c.value, j, got[j], o))
			}
			if ey != nil || ex != nil || len(byY) != len(got) || len(byX) != len(got) || !scaledOK(byY[j], got[j], 2, scale) || !scaledOK(byX[j], got[j], math.Ldexp(1, c.power), scale) {
				failed = append(failed, r["case"]+": route P scale rule of "+c.value)
			}
		}
	}
	if rp.rows == 0 {
		failed = append(failed, "no rows of "+item+" in "+base)
	}
	if len(failed) > 0 {
		t.Errorf("failed rows: %s (%s):\n%s", item, base, strings.Join(failed, "\n"))
	}
	return rp
}

func replaySlopes[T Float](t replayTB, item string, f func(replayInput[T]) ([]T, error)) report {
	return replay(t, "slopes", item, nil, f)
}

func replayPoints[T Float](t replayTB, item string, f func(replayInput[T]) ([3]T, error)) report {
	return replay(t, "points", item, []column{{"value", "s0", 0}, {"d1", "s1", -1}, {"d2", "s2", -2}}, func(in replayInput[T]) ([]T, error) { v, e := f(in); return v[:], e })
}

func replayIntegrals[T Float](t replayTB, item string, f func(replayInput[T]) (T, error)) report {
	return replay(t, "integrals", item, []column{{"integral", "scale", 1}}, func(in replayInput[T]) ([]T, error) { v, e := f(in); return []T{v}, e })
}

func replayGrid2d[T Float](t replayTB, item string, f func(replayInput[T]) ([3]T, error)) report {
	return replay(t, "grid2d", item, []column{{"value", "s0", 0}, {"dx", "sx", -1}, {"dy", "sy", -1}}, func(in replayInput[T]) ([]T, error) { v, e := f(in); return v[:], e })
}
