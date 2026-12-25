package interp

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func ndAxes(s string) [][]float64 {
	axes := make([][]float64, 0, 8)
	for _, a := range strings.Split(s, "|") {
		axes = append(axes, tsvList(a))
	}
	return axes
}

func ndTol(z []float64) float64 { return 1 + 16*maxAbs(z) }

func TestNDGridReplayReferenceRows(t *testing.T) {
	counts := map[string]int{}
	for _, r := range tsvRows(t, "tests/ndgrid_data/ndgrid.tsv") {
		axes, z, p, want := ndAxes(r[1]), tsvList(r[2]), tsvList(r[3]), tsvList(r[4])
		counts[r[0]]++
		switch r[0] {
		case "linear":
			tol := 1e-13 * ndTol(z)
			g := make([]float64, len(axes))
			v, err := LinearNDGrad(axes, z, p, OutsideError, g)
			if err != nil || math.Abs(v-want[0]) > tol {
				t.Fatalf("linear %v want %v err %v", v, want[0], err)
			}
			for k := range g {
				if math.Abs(g[k]-want[1+k]) > 8*tol {
					t.Fatalf("grad %v want %v", g, want)
				}
			}
			if v2, err := LinearND(axes, z, p, OutsideError); err != nil || v2 != v {
				t.Fatalf("LinearND %v %v", v2, err)
			}
		case "nearest":
			if v, err := NearestND(axes, z, p, OutsideError); err != nil || v != want[0] {
				t.Fatalf("nearest %v want %v err %v", v, want[0], err)
			}
		case "cubic3":
			x, y, w := axes[0], axes[1], axes[2]
			slopes := make([]float64, TricubicSlopesLen(len(x), len(y), len(w)))
			if err := TricubicSlopes(x, y, w, z, make([]float64, 3*8), slopes); err != nil {
				t.Fatal(err)
			}
			out, err := Tricubic(x, y, w, z, slopes, [3]float64{p[0], p[1], p[2]}, OutsideError)
			if err != nil {
				t.Fatal(err)
			}
			for k := range 4 {
				if math.Abs(out[k]-want[k]) > 1e-11*ndTol(z) {
					t.Fatalf("tricubic %v want %v", out, want)
				}
			}
		}
	}
	if counts["linear"] < 10 || counts["nearest"] < 10 || counts["cubic3"] != 4 {
		t.Fatalf("rows %v", counts)
	}
}

func TestNDGridTwoAxesEqualBilinear(t *testing.T) {
	x, y := []float64{0, 0.5, 2, 2.25}, []float64{-1, 0.25, 3}
	z := make([]float64, 12)
	for i := range z {
		z[i] = float64(i*i%7) - 2.5
	}
	for _, p := range [][2]float64{{0.1, -0.5}, {1.3, 2.9}, {2.25, 3}, {0, -1}, {2, 0.25}} {
		b, err := Bilinear(x, y, z, p, ExtrapolateError)
		if err != nil {
			t.Fatal(err)
		}
		g := make([]float64, 2)
		v, err := LinearNDGrad([][]float64{x, y}, z, p[:], OutsideError, g)
		if err != nil || [3]float64{v, g[0], g[1]} != b {
			t.Fatalf("%v: %v %v want %v", p, v, g, b)
		}
	}
}

func TestNDGridOutsideRules(t *testing.T) {
	a := []float64{0, 1}
	z := []float64{0, 3, 2, 5, 1, 4, 3, 6}
	if _, err := Linear3(a, a, a, z, [3]float64{2, 0.5, 0.5}, OutsideError); !errors.Is(err, ErrOutsideGrid) {
		t.Fatalf("want outside grid, got %v", err)
	}
	r, err := Linear3(a, a, a, z, [3]float64{2, 0.5, 0.5}, OutsideEdge)
	if err != nil || r != [4]float64{3.5, 0, 2, 3} {
		t.Fatalf("edge %v %v", r, err)
	}
	r, err = Linear3(a, a, a, z, [3]float64{2, 0.5, 0.5}, OutsideExtend)
	if err != nil || r != [4]float64{4.5, 1, 2, 3} {
		t.Fatalf("extend %v %v", r, err)
	}
}

func TestNDGridInvalidInputs(t *testing.T) {
	a := []float64{0, 1}
	z := []float64{0, 3, 2, 5, 1, 4, 3, 6}
	if _, err := LinearND([][]float64{a, a, a}, z, []float64{0.5, math.NaN(), 0.5}, OutsideError); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("NaN point: %v", err)
	}
	if _, err := LinearND([][]float64{a, a, a}, z[:7], []float64{0.5, 0.5, 0.5}, OutsideError); !errors.Is(err, ErrLengthMismatch) {
		t.Fatalf("short z: %v", err)
	}
	if _, err := LinearND(nil, z, nil, OutsideError); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("no axes: %v", err)
	}
	if _, err := LinearNDGrad([][]float64{a, a, a}, z, []float64{0.5, 0.5, 0.5}, OutsideError, make([]float64, 2)); !errors.Is(err, ErrLengthMismatch) {
		t.Fatalf("grad length: %v", err)
	}
	if err := TricubicSlopes(a, a, a, z, make([]float64, 5), make([]float64, 56)); !errors.Is(err, ErrBufferTooShort) {
		t.Fatalf("work: %v", err)
	}
}

func TestTricubicReproducesCubicProduct(t *testing.T) {
	ax := []float64{0, 1, 2, 3, 4}
	f := func(x, y, w float64) float64 { return x*x*x + 2*y*y - x*y*w + w }
	z := make([]float64, 125)
	for i := range 5 {
		for j := range 5 {
			for k := range 5 {
				z[(i*5+j)*5+k] = f(ax[i], ax[j], ax[k])
			}
		}
	}
	slopes := make([]float64, TricubicSlopesLen(5, 5, 5))
	if err := TricubicSlopes(ax, ax, ax, z, make([]float64, 15), slopes); err != nil {
		t.Fatal(err)
	}
	out, err := Tricubic(ax, ax, ax, z, slopes, [3]float64{1.5, 2.25, 0.5}, OutsideError)
	if err != nil || math.Abs(out[0]-f(1.5, 2.25, 0.5)) > 1e-11 {
		t.Fatalf("%v %v", out, err)
	}
}
