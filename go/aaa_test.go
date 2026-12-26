package interp

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"
)

func aaaList(s string) []float64 {
	parts := strings.Split(s, ";")
	v := make([]float64, len(parts))
	for i, p := range parts {
		x, err := strconv.ParseFloat(p, 64)
		if err != nil {
			panic(err)
		}
		v[i] = x
	}
	return v
}

func TestAaaReplaysReferenceFile(t *testing.T) {
	data := repoFile(t, "tests/aaa_data/aaa.tsv")
	if data == nil {
		return
	}
	seen := 0
	for _, l := range strings.Split(string(data), "\n") {
		if l == "" || strings.HasPrefix(l, "#") {
			continue
		}
		c := strings.Split(l, "\t")
		tol, err := strconv.ParseFloat(c[1], 64)
		if err != nil {
			t.Fatal(err)
		}
		deg, err := strconv.Atoi(c[2])
		if err != nil {
			t.Fatal(err)
		}
		z, f, q, e := aaaList(c[3]), aaaList(c[4]), aaaList(c[5]), aaaList(c[6])
		bound := 1e-8
		switch c[0] {
		case "rational33":
			bound = 1e-12
		case "exp":
			bound = 1e-14
		}
		out := make([]float64, 3*deg)
		m, err := AaaFit(z, f, tol, deg, out, make([]float64, AaaWorkLen(len(z), deg)))
		if err != nil {
			t.Fatal(err)
		}
		for i, x := range q {
			v, err := AaaEval(out[:3*m], x)
			if err != nil || math.Abs(v-e[i])/math.Max(1, math.Abs(e[i])) >= bound {
				t.Fatalf("%s %v: %v %v %v", c[0], x, v, e[i], err)
			}
		}
		seen++
	}
	if seen < 3 {
		t.Fatalf("only %d rows", seen)
	}
}

func TestAaaFloat32AndInvalidInputs(t *testing.T) {
	z := make([]float32, 20)
	f := make([]float32, 20)
	for i := range z {
		z[i] = -1 + float32(i)/9.5
		f[i] = 1 / (z[i] + 2)
	}
	out := make([]float32, 12)
	m, err := AaaFit(z, f, 1e-5, 4, out, make([]float32, AaaWorkLen(20, 4)))
	if err != nil {
		t.Fatal(err)
	}
	if v, err := AaaEval(out[:3*m], 0.25); err != nil || math.Abs(float64(v)-1/2.25) > 1e-4 {
		t.Errorf("f32 %v %v", v, err)
	}
	zd := []float64{0, 1, 1}
	fd := []float64{0, 1, 2}
	o := make([]float64, 6)
	w := make([]float64, AaaWorkLen(3, 2))
	if _, err := AaaFit(zd, fd, 1e-8, 2, o, w); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("equal points: %v", err)
	}
	if _, err := AaaFit(zd[:2], fd, 1e-8, 2, o, w); !errors.Is(err, ErrLengthMismatch) {
		t.Errorf("length: %v", err)
	}
	if _, err := AaaFit(zd[:1], fd[:1], 1e-8, 2, o, w); !errors.Is(err, ErrTooFewPoints) {
		t.Errorf("few: %v", err)
	}
	if _, err := AaaFit([]float64{0, 1}, fd[:2], 1e-8, 61, o, w); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("degree: %v", err)
	}
	if _, err := AaaFit([]float64{0, 1}, fd[:2], 1e-8, 2, o[:5], w); !errors.Is(err, ErrBufferTooShort) {
		t.Errorf("out: %v", err)
	}
	if _, err := AaaEval([]float64{1, 2}, 0); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("eval len: %v", err)
	}
	if _, err := AaaEval([]float64{1, 5, 1}, math.NaN()); !errors.Is(err, ErrNotFinite) {
		t.Errorf("eval nan: %v", err)
	}
	if v, err := AaaEval([]float64{1, 5, 1}, 3); err != nil || v != 5 {
		t.Errorf("const %v %v", v, err)
	}
}

func ExampleAaaFit() {
	z := []float64{0, 1, 2, 3, 4, 5}
	f := []float64{1, 1.0 / 2, 1.0 / 3, 1.0 / 4, 1.0 / 5, 1.0 / 6}
	out := make([]float64, 3*5)
	m, err := AaaFit(z, f, 1e-12, 5, out, make([]float64, AaaWorkLen(len(z), 5)))
	if err != nil {
		panic(err)
	}
	v, err := AaaEval(out[:3*m], 2.5)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%d %.6f\n", m, v)
	// Output: 2 0.285714
}
