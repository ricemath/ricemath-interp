package interp

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// tsvList splits a "a;b;c" field into floats.
func tsvList(s string) []float64 {
	if s == "" {
		return nil
	}
	var out []float64
	for _, p := range strings.Split(s, ";") {
		v, err := strconv.ParseFloat(p, 64)
		if err != nil {
			panic(err)
		}
		out = append(out, v)
	}
	return out
}

func tsvPair(s string) ([]float64, []float64) {
	a, b, _ := strings.Cut(s, "|")
	return tsvList(a), tsvList(b)
}

func tsvRows(path string) [][]string {
	data, err := os.ReadFile(path) //nolint:gosec // test reads a reference file of tests/
	if err != nil {
		panic(err)
	}
	var rows [][]string
	for _, l := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if !strings.HasPrefix(l, "#") {
			rows = append(rows, strings.Split(l, "\t"))
		}
	}
	return rows
}

func tsvNum(s string) float64 {
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		panic(err)
	}
	return v
}

func maxAbs(v []float64) float64 {
	m := 0.0
	for _, q := range v {
		m = math.Max(m, math.Abs(q))
	}
	return m
}

func within(t *testing.T, got, want, scale, kEps float64, what string) {
	t.Helper()
	if math.Abs(got-want) > kEps*0x1p-52*math.Max(scale, 1) {
		t.Fatalf("%s: got %v want %v", what, got, want)
	}
}

func TestBsplineReplayReferenceRows(t *testing.T) {
	for _, r := range tsvRows("../tests/bspline_data/bspline.tsv") {
		k := int(tsvNum(r[1]))
		switch r[0] {
		case "basis":
			replayBasis(t, r, k)
		case "value":
			replayValue(t, r, k)
		case "integral":
			replayIntegral(t, r, k)
		case "interp":
			replayInterp(t, r, k)
		case "lsq":
			replayLsq(t, r, k)
		}
	}
}

func replayBasis(t *testing.T, r []string, k int) {
		knots, x, want := tsvList(r[2]), tsvNum(r[4]), tsvList(r[6])
		out := make([]float64, 8)
		i, err := BsplineBasis(knots, k, x, out)
		if err != nil {
			t.Fatal(err)
		}
		full := make([]float64, len(want))
		for m := 0; m <= k; m++ {
			full[i-k+m] = out[m]
		}
		for j := range want {
			within(t, full[j], want[j], 1, 16, "basis")
		}
}

func replayValue(t *testing.T, r []string, k int) {
		knots, c := tsvList(r[2]), tsvList(r[3])
		order := int(tsvNum(r[5]))
		scale := maxAbs(c) * math.Pow(16, float64(order))
		got, err := BsplineDerivative(knots, c, k, tsvNum(r[4]), order, ExtrapolateError)
		if err != nil {
			t.Fatal(err)
		}
		within(t, got, tsvNum(r[6]), scale, 256, "value")
}

func replayIntegral(t *testing.T, r []string, k int) {
		knots, c, ab := tsvList(r[2]), tsvList(r[3]), tsvList(r[4])
		got, err := BsplineIntegral(knots, c, k, ab[0], ab[1])
		if err != nil {
			t.Fatal(err)
		}
		within(t, got, tsvNum(r[6]), maxAbs(c), 256, "integral")
}

func replayInterp(t *testing.T, r []string, k int) {
		x, y := tsvList(r[3]), tsvList(r[4])
		left, right := tsvPair(r[5])
		q, want := tsvPair(r[6])
		n, h := len(x), (max(k, 1)-1)/2
		nt, nc := n+k+1, n
		end := BsplineEnd[float64]{Kind: BsplineEndNotAKnot}
		if r[2] != "nak" {
			nt, nc = n+2*h+k+1, n+2*h
			end = BsplineEnd[float64]{Kind: BsplineEndNatural}
			if r[2] != "natural" {
				end = BsplineEnd[float64]{Kind: BsplineEndClamped, Left: left, Right: right}
			}
		}
		kn, c := make([]float64, nt), make([]float64, nc)
		if err := BsplineInterpolateEnd(x, y, k, end, kn, c, make([]float64, BsplineWorkLen(nc, k))); err != nil {
			t.Fatal(err)
		}
		for j := range q {
			got, err := BsplineValue(kn, c, k, q[j])
			if err != nil {
				t.Fatal(err)
			}
			within(t, got, want[j], 9, 4096, "interp")
		}
}

func replayLsq(t *testing.T, r []string, k int) {
		knots, xs, ys := tsvList(r[2]), tsvList(r[3]), tsvList(r[4])
		q, want := tsvPair(r[6])
		n := len(knots) - k - 1
		c := make([]float64, n)
		if err := BsplineLeastSquares(knots, xs, ys, k, c, make([]float64, BsplineWorkLen(n, k))); err != nil {
			t.Fatal(err)
		}
		for j := range q {
			got, err := BsplineValue(knots, c, k, q[j])
			if err != nil {
				t.Fatal(err)
			}
			within(t, got, want[j], 2, 1e6, "lsq")
		}
}

func TestBsplineInsertKnotKeepsCurve(t *testing.T) {
	knots := []float64{0, 0, 0, 0, 0.4, 1, 1, 1, 1}
	c := []float64{1, -2, 0.5, 3, 2}
	t2, c2 := make([]float64, 10), make([]float64, 6)
	if err := BsplineInsertKnot(knots, c, 3, 0.7, t2, c2); err != nil {
		t.Fatal(err)
	}
	for _, q := range []float64{0, 0.1, 0.4, 0.55, 0.9, 1} {
		a, _ := BsplineValue(knots, c, 3, q)
		b, _ := BsplineValue(t2, c2, 3, q)
		if math.Abs(a-b) > 1e-14 {
			t.Fatalf("q=%v: %v vs %v", q, a, b)
		}
	}
}

func TestBsplineInvalidInput(t *testing.T) {
	knots := []float64{0, 0, 0, 0, 1, 1, 1, 1}
	c := []float64{1, 2, 3, 4}
	if _, err := BsplineValue(knots, c, 3, 2); !errors.Is(err, ErrOutsideGrid) {
		t.Fatalf("outside: %v", err)
	}
	if _, err := BsplineValue(knots, c, 8, 0.5); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("degree: %v", err)
	}
	if _, err := BsplineValue(knots, c, 3, math.NaN()); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("nan: %v", err)
	}
	if _, err := BsplineValue(knots, c[:3], 3, 0.5); !errors.Is(err, ErrLengthMismatch) {
		t.Fatalf("length: %v", err)
	}
	if _, err := BsplineIntegral(knots, c, 3, 0, 2); !errors.Is(err, ErrOutsideGrid) {
		t.Fatalf("integral: %v", err)
	}
	if err := BsplineInterpolate([]float64{0, 1, 1, 2}, []float64{0, 1, 2, 3}, 3, make([]float64, 8), make([]float64, 4), make([]float64, 40)); !errors.Is(err, ErrNotIncreasing) {
		t.Fatalf("grid: %v", err)
	}
}

func TestDocsGoHoldsSplineExample(t *testing.T) {
	src, err := os.ReadFile("spline_example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	var code []string
	in := false
	for _, l := range strings.Split(string(src), "\n") {
		switch s := strings.TrimSpace(l); {
		case s == "// docs-splines:start":
			in = true
		case s == "// docs-splines:end":
			in = false
		case in:
			code = append(code, strings.TrimPrefix(l, "\t"))
		}
	}
	doc := string(repoFile(t, "docs/go.md"))
	if !strings.Contains(doc, "```go\n"+strings.Join(code, "\n")+"\n```") {
		t.Fatal("docs/go.md does not hold the code of ExampleBsplineInterpolate")
	}
}
