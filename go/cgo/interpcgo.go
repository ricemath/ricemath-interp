//go:build cgo

package interpcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_interp_capi.a -ldl -lpthread -lm
#include "ricemath_interp.h"
#define BRIDGES(S,T) \
static int32_t slope##S(int op, const void *x, const void *y, size_t n, \
 int kind, double left, double right, void *work, void *d) { \
 rm_interp_end##S end = {kind, (T)left, (T)right}; \
 switch (op) { \
 case 0: return rm_interp_cubic_spline_slopes##S(x,y,n,end,work,d); \
 case 1: return rm_interp_periodic_spline_slopes##S(x,y,n,work,d); \
 case 2: return rm_interp_pchip_slopes##S(x,y,n,d); \
 case 3: return rm_interp_akima_slopes##S(x,y,n,d); \
 default: return rm_interp_makima_slopes##S(x,y,n,d); \
 } \
} \
static int32_t curve##S(int op, const void *x, const void *y, const void *d, \
 size_t n, int ext, double a, double b, void *out) { \
 rm_interp_curve##S c = {x,y,d,n,ext}; \
 switch (op) { \
 case 0: return rm_interp_linear_eval##S(&c,(T)a,out); \
 case 1: return rm_interp_linear_integral##S(&c,(T)a,(T)b,out); \
 case 2: return rm_interp_cubic_eval##S(&c,(T)a,out); \
 default: return rm_interp_cubic_integral##S(&c,(T)a,(T)b,out); \
 } \
} \
static int32_t grid##S(int op, const void *x, size_t nx, const void *y, size_t ny, \
 const void *z, const void *slopes, void *work, void *dest, double px, double py, int ext, void *out) { \
 rm_interp_grid2##S g = {x,nx,y,ny,z}; \
 switch (op) { \
 case 0: return rm_interp_bilinear##S(&g,(T)px,(T)py,ext,out); \
 case 1: return rm_interp_bicubic_slopes##S(&g,work,dest); \
 default: return rm_interp_bicubic##S(&g,slopes,(T)px,(T)py,ext,out); \
 } \
}
BRIDGES(, double)
BRIDGES(_f32, float)
*/
import "C"

import (
	"fmt"
	"unsafe"

	interp "github.com/ricemath/ricemath-interp-rust/go"
)

// pointer borrows numeric storage only for a synchronous C call. Empty slices
// use a live dummy: the C ABI requires non-null pointers even for zero counts.
func pointer[T interp.Float](v []T) unsafe.Pointer {
	if len(v) == 0 {
		return unsafe.Pointer(new(T))
	}
	return unsafe.Pointer(&v[0])
}
func small[T interp.Float]() bool { return T(1)+T(0x1p-24) == T(1) }
func status(code C.int32_t, replay func() error, result string) error {
	if code == 0 {
		return nil
	}
	kind := int(code) & 255
	if kind >= 1 && kind <= 8 {
		if err := replay(); err != nil {
			return err
		}
		if kind == 7 {
			return &interp.OutsideGridError{}
		}
		if kind == 8 {
			return &interp.OutOfRangeError{Name: result}
		}
	}
	return fmt.Errorf("interpcgo: C status %s (kind %d, argument %d)", C.GoString(C.rm_interp_error_kind_name(code)), kind, (int(code)>>8)-1)
}

func checkGrid[T interp.Float](name string, x []T, minPoints int) error {
	if minPoints < 0 {
		return interp.CheckGrid(name, x, minPoints)
	}
	var code C.int32_t
	if small[T]() {
		code = C.rm_interp_check_grid_f32((*C.float)(pointer(x)), C.size_t(len(x)), C.size_t(minPoints))
	} else {
		code = C.rm_interp_check_grid((*C.double)(pointer(x)), C.size_t(len(x)), C.size_t(minPoints))
	}
	return status(code, func() error { return interp.CheckGrid(name, x, minPoints) }, "")
}

func checkValues[T interp.Float](name string, v []T, length int) error {
	if len(v) != length {
		return interp.CheckValues(name, v, length)
	}
	var code C.int32_t
	if small[T]() {
		code = C.rm_interp_check_values_f32((*C.float)(pointer(v)), C.size_t(len(v)))
	} else {
		code = C.rm_interp_check_values((*C.double)(pointer(v)), C.size_t(len(v)))
	}
	return status(code, func() error { return interp.CheckValues(name, v, length) }, "")
}

func findInterval[T interp.Float](x []T, t T) int {
	// The Go API permits unchecked grids and short slices. C validates grids.
	var out C.size_t
	var code C.int32_t
	if small[T]() {
		code = C.rm_interp_find_interval_f32((*C.float)(pointer(x)), C.size_t(len(x)), C.float(t), &out)
	} else {
		code = C.rm_interp_find_interval((*C.double)(pointer(x)), C.size_t(len(x)), C.double(t), &out)
	}
	if code != 0 {
		return interp.FindInterval(x, t)
	}
	return int(out)
}

func goSlope[T interp.Float](op int, x, y []T, end interp.EndCondition[T], work, d []T) error {
	switch op {
	case 0:
		return interp.CubicSplineSlopes(x, y, end, work, d)
	case 1:
		return interp.PeriodicSplineSlopes(x, y, work, d)
	case 2:
		return interp.PchipSlopes(x, y, d)
	case 3:
		return interp.AkimaSlopes(x, y, d)
	default:
		return interp.MakimaSlopes(x, y, d)
	}
}

func slope[T interp.Float](op int, x, y []T, end interp.EndCondition[T], work, d []T) error {
	need := 0
	if op == 0 {
		need = len(x)
	}
	if op == 1 {
		need = 2 * len(x)
	}
	replay := func() error { return goSlope(op, x, y, end, make([]T, len(work)), make([]T, len(d))) }
	if len(y) != len(x) || len(d) != len(x) || len(work) < need {
		return replay()
	}
	// Separate writable storage satisfies the C no-alias contract even when the
	// caller reuses an input slice as an output slice.
	scratch, out := make([]T, need), make([]T, len(d))
	var code C.int32_t
	if small[T]() {
		code = C.slope_f32(C.int(op), pointer(x), pointer(y), C.size_t(len(x)), C.int(end.Kind), C.double(end.Left), C.double(end.Right), pointer(scratch), pointer(out))
	} else {
		code = C.slope(C.int(op), pointer(x), pointer(y), C.size_t(len(x)), C.int(end.Kind), C.double(end.Left), C.double(end.Right), pointer(scratch), pointer(out))
	}
	err := status(code, replay, "d")
	if err == nil {
		copy(work, scratch)
		copy(d, out)
	}
	return err
}

func curveCall[T interp.Float](x, y, d []T, ext interp.Extrapolate, a, b T, integral, cubic bool) ([3]T, error) {
	var out [3]T
	replay := func() error {
		if cubic {
			c, e := interp.NewPiecewiseCubic(x, y, d, ext)
			if e != nil {
				return e
			}
			if integral {
				_, e = c.Integral(a, b)
			} else {
				_, e = c.Eval(a)
			}
			return e
		}
		c, e := interp.NewLinear(x, y, ext)
		if e != nil {
			return e
		}
		if integral {
			_, e = c.Integral(a, b)
		} else {
			_, e = c.Eval(a)
		}
		return e
	}
	if len(y) != len(x) || (cubic && len(d) != len(x)) {
		return out, replay()
	}
	op := 0
	if integral {
		op++
	}
	if cubic {
		op += 2
	}
	var code C.int32_t
	if small[T]() {
		code = C.curve_f32(C.int(op), pointer(x), pointer(y), pointer(d), C.size_t(len(x)), C.int(ext), C.double(a), C.double(b), pointer(out[:]))
	} else {
		code = C.curve(C.int(op), pointer(x), pointer(y), pointer(d), C.size_t(len(x)), C.int(ext), C.double(a), C.double(b), pointer(out[:]))
	}
	return out, status(code, replay, "value")
}

func goGrid[T interp.Float](op int, x, y, z, s, work, d []T, p [2]T, ext interp.Extrapolate) ([3]T, error) {
	switch op {
	case 0:
		return interp.Bilinear(x, y, z, p, ext)
	case 1:
		return [3]T{}, interp.BicubicSlopes(x, y, z, work, d)
	default:
		return interp.Bicubic(x, y, z, s, p, ext)
	}
}

func grid[T interp.Float](op int, x, y, z, s, work, d []T, p [2]T, ext interp.Extrapolate) ([3]T, error) {
	var out [3]T
	n, need := len(x)*len(y), 3*max(len(x), len(y))
	replay := func() error {
		_, e := goGrid(op, x, y, z, s, make([]T, len(work)), make([]T, len(d)), p, ext)
		return e
	}
	if len(z) != n || (op == 1 && (len(d) != 3*n || len(work) < need)) || (op == 2 && len(s) != 3*n) {
		return out, replay()
	}
	var scratch, dest []T
	if op == 1 {
		scratch, dest = make([]T, need), make([]T, len(d))
	}
	var code C.int32_t
	if small[T]() {
		code = C.grid_f32(C.int(op), pointer(x), C.size_t(len(x)), pointer(y), C.size_t(len(y)), pointer(z), pointer(s), pointer(scratch), pointer(dest), C.double(p[0]), C.double(p[1]), C.int(ext), pointer(out[:]))
	} else {
		code = C.grid(C.int(op), pointer(x), C.size_t(len(x)), pointer(y), C.size_t(len(y)), pointer(z), pointer(s), pointer(scratch), pointer(dest), C.double(p[0]), C.double(p[1]), C.int(ext), pointer(out[:]))
	}
	result := "value"
	if op == 1 {
		result = "slopes"
	}
	err := status(code, replay, result)
	if err == nil && op == 1 {
		copy(work, scratch)
		copy(d, dest)
	}
	return out, err
}

// CheckGrid checks finite increasing knots; errors match interp.CheckGrid.
func CheckGrid(name string, x []float64, minPoints int) error { return checkGrid(name, x, minPoints) }

// CheckValues checks length and finite values; errors match interp.CheckValues.
func CheckValues(name string, v []float64, length int) error { return checkValues(name, v, length) }

// FindInterval returns the right-hand interval, as in interp.FindInterval.
func FindInterval(x []float64, t float64) int { return findInterval(x, t) }

// CubicSplineSlopes computes Rust slopes; lengths, units and errors match interp.CubicSplineSlopes.
func CubicSplineSlopes(x, y []float64, end interp.EndCondition[float64], work, d []float64) error {
	return slope(0, x, y, end, work, d)
}

// PeriodicSplineSlopes computes Rust slopes; lengths, units and errors match interp.PeriodicSplineSlopes.
func PeriodicSplineSlopes(x, y []float64, work, d []float64) error {
	return slope(1, x, y, interp.NotAKnot[float64](), work, d)
}

// PchipSlopes computes Rust slopes; lengths, units and errors match interp.PchipSlopes.
func PchipSlopes(x, y []float64, d []float64) error {
	return slope(2, x, y, interp.NotAKnot[float64](), nil, d)
}

// AkimaSlopes computes Rust slopes; lengths, units and errors match interp.AkimaSlopes.
func AkimaSlopes(x, y []float64, d []float64) error {
	return slope(3, x, y, interp.NotAKnot[float64](), nil, d)
}

// MakimaSlopes computes Rust slopes; lengths, units and errors match interp.MakimaSlopes.
func MakimaSlopes(x, y []float64, d []float64) error {
	return slope(4, x, y, interp.NotAKnot[float64](), nil, d)
}

// Bilinear returns Rust value and partial derivatives; checks and units match interp.Bilinear.
func Bilinear(x, y, z []float64, p [2]float64, extrapolate interp.Extrapolate) ([3]float64, error) {
	return grid(0, x, y, z, nil, nil, nil, p, extrapolate)
}

// Bicubic returns Rust value and partial derivatives; checks and units match interp.Bicubic.
func Bicubic(x, y, z []float64, slopes []float64, p [2]float64, extrapolate interp.Extrapolate) ([3]float64, error) {
	return grid(2, x, y, z, slopes, nil, nil, p, extrapolate)
}

// BicubicSlopes writes Rust node slopes; lengths and errors match interp.BicubicSlopes.
func BicubicSlopes(x, y, z, work, slopes []float64) error {
	_, e := grid(1, x, y, z, nil, work, slopes, [2]float64{}, interp.ExtrapolateError)
	return e
}

// CheckGridF32 checks finite increasing knots; errors match interp.CheckGrid.
func CheckGridF32(name string, x []float32, minPoints int) error {
	return checkGrid(name, x, minPoints)
}

// CheckValuesF32 checks length and finite values; errors match interp.CheckValues.
func CheckValuesF32(name string, v []float32, length int) error { return checkValues(name, v, length) }

// FindIntervalF32 returns the right-hand interval, as in interp.FindInterval.
func FindIntervalF32(x []float32, t float32) int { return findInterval(x, t) }

// CubicSplineSlopesF32 computes Rust slopes; lengths, units and errors match interp.CubicSplineSlopes.
func CubicSplineSlopesF32(x, y []float32, end interp.EndCondition[float32], work, d []float32) error {
	return slope(0, x, y, end, work, d)
}

// PeriodicSplineSlopesF32 computes Rust slopes; lengths, units and errors match interp.PeriodicSplineSlopes.
func PeriodicSplineSlopesF32(x, y []float32, work, d []float32) error {
	return slope(1, x, y, interp.NotAKnot[float32](), work, d)
}

// PchipSlopesF32 computes Rust slopes; lengths, units and errors match interp.PchipSlopes.
func PchipSlopesF32(x, y []float32, d []float32) error {
	return slope(2, x, y, interp.NotAKnot[float32](), nil, d)
}

// AkimaSlopesF32 computes Rust slopes; lengths, units and errors match interp.AkimaSlopes.
func AkimaSlopesF32(x, y []float32, d []float32) error {
	return slope(3, x, y, interp.NotAKnot[float32](), nil, d)
}

// MakimaSlopesF32 computes Rust slopes; lengths, units and errors match interp.MakimaSlopes.
func MakimaSlopesF32(x, y []float32, d []float32) error {
	return slope(4, x, y, interp.NotAKnot[float32](), nil, d)
}

// BilinearF32 returns Rust value and partial derivatives; checks and units match interp.Bilinear.
func BilinearF32(x, y, z []float32, p [2]float32, extrapolate interp.Extrapolate) ([3]float32, error) {
	return grid(0, x, y, z, nil, nil, nil, p, extrapolate)
}

// BicubicF32 returns Rust value and partial derivatives; checks and units match interp.Bicubic.
func BicubicF32(x, y, z []float32, slopes []float32, p [2]float32, extrapolate interp.Extrapolate) ([3]float32, error) {
	return grid(2, x, y, z, slopes, nil, nil, p, extrapolate)
}

// BicubicSlopesF32 writes Rust node slopes; lengths and errors match interp.BicubicSlopes.
func BicubicSlopesF32(x, y, z, work, slopes []float32) error {
	_, e := grid(1, x, y, z, nil, work, slopes, [2]float32{}, interp.ExtrapolateError)
	return e
}

type (
	curve[T interp.Float] struct {
		x, y, d []T
		ext     interp.Extrapolate
	}
	linear[T interp.Float] struct{ curve[T] }
	cubic[T interp.Float]  struct{ curve[T] }
	// Linear borrows float64 knots and values. Use NewLinear and keep inputs unchanged.
	Linear = linear[float64]
	// LinearF32 borrows float32 knots and values. Use NewLinearF32.
	LinearF32 = linear[float32]
	// PiecewiseCubic borrows float64 knots, values and slopes. Use NewPiecewiseCubic.
	PiecewiseCubic = cubic[float64]
	// PiecewiseCubicF32 borrows float32 knots, values and slopes. Use NewPiecewiseCubicF32.
	PiecewiseCubicF32 = cubic[float32]
)

func newCurve[T interp.Float](x, y, d []T, ext interp.Extrapolate, isCubic bool) (curve[T], error) {
	var e error
	if isCubic {
		_, e = interp.NewPiecewiseCubic(x, y, d, ext)
	} else {
		_, e = interp.NewLinear(x, y, ext)
	}
	if e != nil {
		return curve[T]{}, e
	}
	return curve[T]{x, y, d, ext}, nil
}

// NewLinear validates and borrows inputs as interp.NewLinear does.
func NewLinear(x, y []float64, ext interp.Extrapolate) (Linear, error) {
	c, e := newCurve(x, y, nil, ext, false)
	return linear[float64]{c}, e
}

// NewPiecewiseCubic validates and borrows inputs as interp.NewPiecewiseCubic does.
func NewPiecewiseCubic(x, y []float64, d []float64, ext interp.Extrapolate) (PiecewiseCubic, error) {
	c, e := newCurve(x, y, d, ext, true)
	return cubic[float64]{c}, e
}

// NewLinearF32 validates and borrows inputs as interp.NewLinear does.
func NewLinearF32(x, y []float32, ext interp.Extrapolate) (LinearF32, error) {
	c, e := newCurve(x, y, nil, ext, false)
	return linear[float32]{c}, e
}

// NewPiecewiseCubicF32 validates and borrows inputs as interp.NewPiecewiseCubic does.
func NewPiecewiseCubicF32(x, y []float32, d []float32, ext interp.Extrapolate) (PiecewiseCubicF32, error) {
	c, e := newCurve(x, y, d, ext, true)
	return cubic[float32]{c}, e
}

// Knots returns the borrowed slice.
func (c curve[T]) Knots() []T { return c.x }

// Values returns the borrowed slice.
func (c curve[T]) Values() []T { return c.y }

// Extrapolate returns the outside-grid rule.
func (c curve[T]) Extrapolate() interp.Extrapolate { return c.ext }

// Slopes returns borrowed node slopes in value per coordinate units.
func (c cubic[T]) Slopes() []T { return c.d }

// Eval returns Rust value and first derivative, with interp.Linear's checks and units.
func (c linear[T]) Eval(t T) ([2]T, error) {
	v, e := curveCall(c.x, c.y, c.d, c.ext, t, 0, false, false)
	return [2]T(v[:2]), e
}

// Eval returns Rust value and two derivatives, with interp.PiecewiseCubic's checks and units.
func (c cubic[T]) Eval(t T) ([3]T, error) { return curveCall(c.x, c.y, c.d, c.ext, t, 0, false, true) }

// Value uses Eval with the same checks, errors and units.
func (c linear[T]) Value(t T) (T, error) { v, e := c.Eval(t); return v[0], e }

// Derivative uses Eval with the same checks, errors and units.
func (c linear[T]) Derivative(t T) (T, error) { v, e := c.Eval(t); return v[1], e }

// Integral returns the Rust integral in value times coordinate units.
func (c linear[T]) Integral(a, b T) (T, error) {
	v, e := curveCall(c.x, c.y, c.d, c.ext, a, b, true, false)
	return v[0], e
}

// Value uses Eval with the same checks, errors and units.
func (c cubic[T]) Value(t T) (T, error) { v, e := c.Eval(t); return v[0], e }

// Derivative uses Eval with the same checks, errors and units.
func (c cubic[T]) Derivative(t T) (T, error) { v, e := c.Eval(t); return v[1], e }

// SecondDerivative uses Eval with the same checks, errors and units.
func (c cubic[T]) SecondDerivative(t T) (T, error) { v, e := c.Eval(t); return v[2], e }

// Integral returns the Rust integral in value times coordinate units.
func (c cubic[T]) Integral(a, b T) (T, error) {
	v, e := curveCall(c.x, c.y, c.d, c.ext, a, b, true, true)
	return v[0], e
}
