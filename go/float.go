// Package interp uses Go math wrappers. Abs is exact, including float32.
// Sqrt is correctly rounded in float64. FMA uses math.FMA rather than libm.
// Float32 sqrt and FMA compute in float64 then round again: bits can differ
// from libm's float32 results; the shared fixture tolerances still apply.
package interp

import "math"

func is32[T Float]() bool { return T(1)+T(0x1p-24) == T(1) }
func epsilon[T Float]() T {
	if is32[T]() {
		return T(0x1p-23)
	}
	return T(0x1p-52)
}
func fromF64[T Float](v float64) T { return T(v) }
func fromU32[T Float](v uint32) T  { return T(v) }
func toF64[T Float](v T) float64   { return float64(v) }
func abs[T Float](v T) T           { return T(math.Abs(float64(v))) }
func sqrt[T Float](v T) T          { return T(math.Sqrt(float64(v))) }
func mulAdd[T Float](v, a, b T) T  { return T(math.FMA(float64(v), float64(a), float64(b))) }
func isNaN[T Float](v T) bool      { return math.IsNaN(float64(v)) }
func isFinite[T Float](v T) bool   { return !isNaN(v) && !math.IsInf(float64(v), 0) }
func checkPoint[T Float](name string, v T) error {
	if !isFinite(v) {
		return &InvalidInputError{name, "must be finite"}
	}
	return nil
}
