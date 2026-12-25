package interp

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

func scKernel(s string) (Kernel, bool) {
	k, ok := map[string]Kernel{"thin_plate": KernelThinPlate, "cubic": KernelCubic, "gaussian": KernelGaussian, "multiquadric": KernelMultiquadric}[s]
	return k, ok
}

func scPoints(s string) []float64 {
	out := make([]float64, 0, 16)
	for _, a := range strings.Split(s, "|") {
		out = append(out, tsvList(a)...)
	}
	return out
}

func scFit(k Kernel, dim int, pts, y []float64, shape float64) ([]float64, error) {
	coef := make([]float64, RBFCoefLen(k, dim, len(y)))
	_, err := RBFFit(k, dim, pts, y, shape, 0, make([]float64, RBFWorkLen(k, dim, len(y))), coef)
	return coef, err
}

func TestScatteredReplayReferenceRows(t *testing.T) {
	rbf, idw := 0, 0
	for _, r := range tsvRows(t, "tests/scattered_data/scattered.tsv") {
		dim, derr := strconv.Atoi(r[2])
		if derr != nil {
			t.Fatal(derr)
		}
		pts, y, q, want := scPoints(r[5]), tsvList(r[6]), tsvList(r[7]), tsvNum(r[8])
		switch r[0] {
		case "rbf":
			k, _ := scKernel(r[1])
			shape, smooth := tsvNum(r[3]), tsvNum(r[4])
			coef := make([]float64, RBFCoefLen(k, dim, len(y)))
			cond, err := RBFFit(k, dim, pts, y, shape, smooth, make([]float64, RBFWorkLen(k, dim, len(y))), coef)
			if err != nil {
				t.Fatal(err)
			}
			// The Rust test uses 1e-8. Two Gaussian rows have a condition estimate near 2.5e11,
			// where the exp of the Go math package and the one of Rust differ in the last bit and
			// that is amplified; for them the tolerance is 1e-6.
			tol := 1e-8
			if cond > 1e10 {
				tol = 1e-6
			}
			v, err := RBFValue(k, dim, pts, coef, shape, q)
			if err != nil || math.Abs(v-want)/(1+math.Abs(want)) >= tol {
				t.Fatalf("rbf %s dim %d: %v want %v err %v", r[1], dim, v, want, err)
			}
			rbf++
		case "idw":
			power, perr := strconv.ParseUint(r[4], 10, 32)
			if perr != nil {
				t.Fatal(perr)
			}
			v, err := IDWValue(dim, pts, y, uint32(power), q)
			if err != nil || math.Abs(v-want) > 1e-13*(1+math.Abs(want)) {
				t.Fatalf("idw %v want %v err %v", v, want, err)
			}
			idw++
		}
	}
	if rbf != 72 || idw != 27 {
		t.Fatalf("rows rbf %d idw %d", rbf, idw)
	}
}

func TestRBFPlaneIsExact(t *testing.T) {
	pts := []float64{0, 0, 1, 0, 0, 1, 1, 1}
	y := []float64{1, 3, 4, 6}
	coef, err := scFit(KernelThinPlate, 2, pts, y, 1)
	if err != nil {
		t.Fatal(err)
	}
	if v, err := RBFValue(KernelThinPlate, 2, pts, coef, 1, []float64{0.5, 0.5}); err != nil || math.Abs(v-3.5) > 1e-12 {
		t.Fatalf("%v %v", v, err)
	}
	if v, err := IDWValue(1, []float64{0, 1}, []float64{10, 20}, 2, []float64{0.5}); err != nil || v != 15 {
		t.Fatalf("idw %v %v", v, err)
	}
}

func TestScatteredInvalidInputs(t *testing.T) {
	pts := []float64{0, 0, 1, 0, 0, 1, 0, 0}
	y := []float64{1, 2, 3, 4}
	_, err := scFit(KernelThinPlate, 2, pts, y, 1)
	var dup *DuplicatePointsError
	if !errors.As(err, &dup) || dup.First != 0 || dup.Second != 3 || !errors.Is(err, ErrDuplicatePoints) {
		t.Fatalf("duplicate: %v", err)
	}
	if _, err := scFit(KernelGaussian, 2, pts[:6], y[:3], 0); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("shape: %v", err)
	}
	if _, err := scFit(KernelThinPlate, 4, pts, y, 1); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("dim: %v", err)
	}
	// Three points on one line cannot fix a plane tail.
	if _, err := scFit(KernelThinPlate, 2, []float64{0, 0, 1, 1, 2, 2}, []float64{1, 2, 3}, 1); !errors.Is(err, ErrIllConditioned) {
		t.Fatalf("line: %v", err)
	}
	if _, err := IDWValue(1, []float64{0, 1}, []float64{1, 2}, 0, []float64{0.5}); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("power: %v", err)
	}
	if _, err := IDWValue(1, []float64{0, 1}, []float64{1, 2}, 2, []float64{0.5, 1}); !errors.Is(err, ErrLengthMismatch) {
		t.Fatalf("p: %v", err)
	}
}
