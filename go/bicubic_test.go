package interp

import (
	"errors"
	"io/fs"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"slices"
	"strings"
	"testing"
)

func replayBicubic[T Float](in replayInput[T]) ([3]T, error) {
	d := make([]T, 3*len(in.x)*len(in.y))
	work := make([]T, 3*max(len(in.x), len(in.y)))
	if err := BicubicSlopes(in.x, in.y, in.z, work, d); err != nil {
		return [3]T{}, err
	}
	return Bicubic(in.x, in.y, in.z, d, in.p, in.ext)
}

func TestBicubicReplay(t *testing.T) {
	for _, r := range []report{
		replayGrid2d(t, "bicubic", replayBicubic[float64]),
		replayGrid2d(t, "bicubic", replayBicubic[float32]),
	} {
		equal(t, []int{r.rows, r.errorRows}, []int{140, 17})
		t.Logf("bicubic: %+v", r)
	}
}

func bicubicCase(t *testing.T, name string) replayInput[float64] {
	t.Helper()
	for _, r := range rowsOf[float64]("grid2d", "bicubic") {
		if r["case"] == name {
			return input[float64](r, 1, 1)
		}
	}
	t.Fatalf("missing bicubic fixture %s", name)
	return replayInput[float64]{}
}

func bicubicNodeSlopes(t *testing.T, in replayInput[float64]) []float64 {
	t.Helper()
	d := make([]float64, 3*len(in.x)*len(in.y))
	if err := BicubicSlopes(in.x, in.y, in.z, make([]float64, 3*max(len(in.x), len(in.y))), d); err != nil {
		t.Fatal(err)
	}
	return d
}

func TestBicubicCubicTensorIsReproducedAtTwentyPoints(t *testing.T) {
	in := bicubicCase(t, "06-cubic-tensor")
	p := func(v float64) float64 { return 1 - v + v*v/2 + v*v*v/4 }
	q := func(v float64) float64 { return 1 - v + v*v*v }
	dp := func(v float64) float64 { return -1 + v + 0.75*v*v }
	dq := func(v float64) float64 { return -1 + 3*v*v }
	for i, x := range in.x {
		for j, y := range in.y {
			in.z[i*len(in.y)+j] = p(x) * q(y)
		}
	}
	d := bicubicNodeSlopes(t, in)
	for i := 0; i < 5; i++ {
		for j := 0; j < 4; j++ {
			x := in.x[0] + (in.x[len(in.x)-1]-in.x[0])*(float64(i)+0.5)/5
			y := in.y[0] + (in.y[len(in.y)-1]-in.y[0])*(float64(j)+0.5)/4
			got := must(Bicubic(in.x, in.y, in.z, d, [2]float64{x, y}, ExtrapolateError))
			for k, want := range [3]float64{p(x) * q(y), dp(x) * q(y), p(x) * dq(y)} {
				if math.Abs(got[k]-want) > 256*epsilon[float64]()*math.Max(math.Abs(want), 1) {
					t.Fatalf("point (%g,%g), component %d: got %g, want %g", x, y, k, got[k], want)
				}
			}
		}
	}
}

func TestBicubicXSlopesMatchEachOneDimensionalSplineBitForBit(t *testing.T) {
	in := bicubicCase(t, "03-uneven")
	d := bicubicNodeSlopes(t, in)
	for j := range in.y {
		line, want := make([]float64, len(in.x)), make([]float64, len(in.x))
		for i := range in.x {
			line[i] = in.z[i*len(in.y)+j]
		}
		if err := CubicSplineSlopes(in.x, line, NotAKnot[float64](), make([]float64, len(in.x)), want); err != nil {
			t.Fatal(err)
		}
		for i := range in.x {
			equal(t, math.Float64bits(d[i*len(in.y)+j]), math.Float64bits(want[i]))
		}
	}
}

func TestBicubicEveryNodeReproducesItsValue(t *testing.T) {
	in := bicubicCase(t, "03-uneven")
	d := bicubicNodeSlopes(t, in)
	scale := 0.0
	for _, v := range in.z {
		scale = math.Max(scale, math.Abs(v))
	}
	for i, x := range in.x {
		for j, y := range in.y {
			got := must(Bicubic(in.x, in.y, in.z, d, [2]float64{x, y}, ExtrapolateError))
			equal(t, math.Abs(got[0]-in.z[i*len(in.y)+j]) <= 64*epsilon[float64]()*scale, true)
		}
	}
}

func bicubicErrorAs(t *testing.T, err, want error) {
	t.Helper()
	target := reflect.New(reflect.TypeOf(want))
	if !errors.As(err, target.Interface()) {
		t.Fatalf("got %v (%T), want %v (%T)", err, err, want, want)
	}
	equal(t, target.Elem().Interface(), want)
}

func TestBicubicSlopesOutputAndWorkLengthsAreCheckedInOrder(t *testing.T) {
	x, z := []float64{0, 1}, make([]float64, 4)
	for _, c := range []struct {
		out, work int
		want      error
	}{
		{11, 0, &LengthMismatchError{"slopes", 12, 11}},
		{13, 6, &LengthMismatchError{"slopes", 12, 13}},
		{12, 5, &BufferTooShortError{"work", 6, 5}},
	} {
		bicubicErrorAs(t, BicubicSlopes(x, x, z, make([]float64, c.work), make([]float64, c.out)), c.want)
	}
	_, err := Bicubic(x, x, z, make([]float64, 11), [2]float64{0.5, 0.5}, ExtrapolateError)
	bicubicErrorAs(t, err, &LengthMismatchError{"slopes", 12, 11})
}

func TestBicubicSlopesErrors(t *testing.T) {
	unit, zero := []float64{0, 1}, make([]float64, 4)
	nan := math.NaN()
	for _, c := range []struct {
		x, y, z []float64
		want    error
	}{
		{nil, nil, nil, &TooFewPointsError{"x", 0, 2}},
		{[]float64{nan}, nil, nil, &TooFewPointsError{"x", 1, 2}},
		{[]float64{0, nan}, nil, nil, &NotFiniteError{"x", 1}},
		{[]float64{0, 0}, nil, nil, &NotIncreasingError{"x", 1}},
		{unit, nil, nil, &TooFewPointsError{"y", 0, 2}},
		{unit, []float64{0, math.Inf(1)}, nil, &NotFiniteError{"y", 1}},
		{unit, []float64{1, 0}, nil, &NotIncreasingError{"y", 1}},
		{unit, unit, nil, &LengthMismatchError{"z", 4, 0}},
		{unit, unit, []float64{nan, 0, 0, 0}, &NotFiniteError{"z", 0}},
		{[]float64{0, 0x1p-1022}, unit, []float64{0, 0, 8, 8}, &OutOfRangeError{"slopes"}},
		{unit, []float64{0, 0x1p-1022}, []float64{0, 8, 0, 8}, &OutOfRangeError{"slopes"}},
		{unit, unit, []float64{0, 0, math.MaxFloat64, -math.MaxFloat64}, &OutOfRangeError{"slopes"}},
		{[]float64{0, 1e-100}, []float64{0, 1e-100}, []float64{0, 1e200, 1e200, 0}, &OutOfRangeError{"slopes"}},
	} {
		bicubicErrorAs(t, BicubicSlopes(c.x, c.y, c.z, make([]float64, 6), make([]float64, 12)), c.want)
	}
	if err := BicubicSlopes(unit, unit, zero, make([]float64, 9), make([]float64, 12)); err != nil {
		t.Fatal(err)
	}
}

func TestBicubicErrors(t *testing.T) {
	unit, zero := []float64{0, 1}, make([]float64, 4)
	d := make([]float64, 12)
	for _, c := range []struct {
		x, y, z, d []float64
		p          [2]float64
		want       error
	}{
		{nil, nil, nil, nil, [2]float64{}, &TooFewPointsError{"x", 0, 2}},
		{unit, nil, nil, nil, [2]float64{}, &TooFewPointsError{"y", 0, 2}},
		{unit, unit, nil, nil, [2]float64{}, &LengthMismatchError{"z", 4, 0}},
		{unit, unit, zero, []float64{math.NaN()}, [2]float64{}, &LengthMismatchError{"slopes", 12, 1}},
		{unit, unit, zero, append([]float64{math.NaN()}, d[1:]...), [2]float64{math.NaN(), 0}, &NotFiniteError{"slopes", 0}},
		{unit, unit, zero, d, [2]float64{-1, math.NaN()}, &InvalidInputError{"p", "must be finite"}},
		{unit, unit, zero, d, [2]float64{math.Inf(1), 0}, &InvalidInputError{"p", "must be finite"}},
		{unit, unit, zero, d, [2]float64{0, 2}, &OutsideGridError{}},
	} {
		_, err := Bicubic(c.x, c.y, c.z, c.d, c.p, ExtrapolateError)
		bicubicErrorAs(t, err, c.want)
	}
	_, err := Bicubic(unit, unit, []float64{0, 0, 2, 2}, d, [2]float64{math.MaxFloat64, 0}, ExtrapolateEndPiece)
	bicubicErrorAs(t, err, &OutOfRangeError{"value"})
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	// Batch and SIMD forms in src/batch.rs are not ported: Go callers loop over scalar functions.
	ports := map[string]any{
		"check_grid": CheckGrid[float64], "check_values": CheckValues[float64], "find_interval": FindInterval[float64],
		"akima_slopes": AkimaSlopes[float64], "makima_slopes": MakimaSlopes[float64], "pchip_slopes": PchipSlopes[float64],
		"cubic_spline_slopes": CubicSplineSlopes[float64], "periodic_spline_slopes": PeriodicSplineSlopes[float64],
		"bilinear": Bilinear[float64], "bicubic_slopes": BicubicSlopes[float64], "bicubic": Bicubic[float64],
	}
	// Generated forms follow the port of their plain function.
	generated := map[string]bool{}
	dir := filepath.Join("..", "src", "generated")
	entries, err := os.ReadDir(dir)
	if err != nil && !os.IsNotExist(err) {
		t.Fatal(err)
	}
	for _, entry := range entries {
		if entry.IsDir() || !strings.HasSuffix(entry.Name(), ".rs") {
			continue
		}
		text, err := fs.ReadFile(os.DirFS(dir), entry.Name())
		if err != nil {
			t.Fatal(err)
		}
		for _, m := range regexp.MustCompile(`(?m)^pub fn (\w+)`).FindAllStringSubmatch(string(text), -1) {
			generated[m[1]] = true
		}
	}
	source := repoFile(t, "src/lib.rs")
	var rust []string
	goNames := make([]string, 0, len(ports))
	for _, m := range regexp.MustCompile(`(?m)^pub use ([a-z_]+)::([^;]+);`).FindAllStringSubmatch(string(source), -1) {
		if m[1] == "batch" {
			continue
		}
		for _, name := range strings.FieldsFunc(m[2], func(r rune) bool { return strings.ContainsRune("{}, \n\t", r) }) {
			switch name {
			case "Error", "Float", "ExactNumber", "Fraction", "EndCondition", "Extrapolate", "Linear", "PiecewiseCubic":
				continue
			}
			// Generated number forms follow the port of their plain function.
			if generated[name] {
				continue
			}
			rust = append(rust, name)
		}
	}
	for name, f := range ports {
		if reflect.TypeOf(f).Kind() != reflect.Func || reflect.ValueOf(f).IsNil() {
			t.Fatalf("%s has no Go function", name)
		}
		goNames = append(goNames, name)
	}
	slices.Sort(rust)
	slices.Sort(goNames)
	equal(t, len(goNames), 11)
	equal(t, rust, goNames)
}
