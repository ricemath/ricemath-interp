package interp

import (
	"errors"
	"fmt"
)

var (
	// ErrTooFewPoints indicates a grid has too few points.
	ErrTooFewPoints = errors.New("a grid has too few points")
	// ErrNotIncreasing indicates a grid is not strictly increasing.
	ErrNotIncreasing = errors.New("a grid is not strictly increasing")
	// ErrNotFinite indicates an input value is not finite.
	ErrNotFinite = errors.New("an input value is not finite")
	// ErrLengthMismatch indicates a slice has the wrong length.
	ErrLengthMismatch = errors.New("a slice has the wrong length")
	// ErrBufferTooShort indicates a work slice is too short.
	ErrBufferTooShort = errors.New("a work slice is too short")
	// ErrInvalidInput indicates an input is invalid.
	ErrInvalidInput = errors.New("an input is invalid")
	// ErrOutsideGrid indicates a point is outside the grid.
	ErrOutsideGrid = errors.New("a point is outside the grid")
	// ErrOutOfRange indicates a computed result is not finite.
	ErrOutOfRange = errors.New("a computed result is not finite")
)

// TooFewPointsError reports that a grid has too few points.
type TooFewPointsError struct {
	Name          string
	Count, Needed int
}

func (e *TooFewPointsError) Error() string {
	return fmt.Sprintf("grid %s has %d points, needs at least %d", e.Name, e.Count, e.Needed)
}

// Is matches the sentinel for TooFewPointsError.
func (e *TooFewPointsError) Is(target error) bool { return target == ErrTooFewPoints }

// NotIncreasingError reports that a grid is not strictly increasing.
type NotIncreasingError struct {
	Name  string
	Index int
}

func (e *NotIncreasingError) Error() string {
	return fmt.Sprintf("grid %s is not strictly increasing at index %d", e.Name, e.Index)
}

// Is matches the sentinel for NotIncreasingError.
func (e *NotIncreasingError) Is(target error) bool { return target == ErrNotIncreasing }

// NotFiniteError reports that an input value is not finite.
type NotFiniteError struct {
	Name  string
	Index int
}

func (e *NotFiniteError) Error() string { return fmt.Sprintf("%s[%d] is not finite", e.Name, e.Index) }

// Is matches the sentinel for NotFiniteError.
func (e *NotFiniteError) Is(target error) bool { return target == ErrNotFinite }

// LengthMismatchError reports that a slice has the wrong length.
type LengthMismatchError struct {
	Name          string
	Expected, Got int
}

func (e *LengthMismatchError) Error() string {
	return fmt.Sprintf("%s has length %d, expected %d", e.Name, e.Got, e.Expected)
}

// Is matches the sentinel for LengthMismatchError.
func (e *LengthMismatchError) Is(target error) bool { return target == ErrLengthMismatch }

// BufferTooShortError reports that a work slice is too short.
type BufferTooShortError struct {
	Name        string
	Needed, Got int
}

func (e *BufferTooShortError) Error() string {
	return fmt.Sprintf("%s has length %d, needs at least %d", e.Name, e.Got, e.Needed)
}

// Is matches the sentinel for BufferTooShortError.
func (e *BufferTooShortError) Is(target error) bool { return target == ErrBufferTooShort }

// InvalidInputError reports that an input is invalid.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string {
	return fmt.Sprintf("invalid input %s: %s", e.Name, e.Reason)
}

// Is matches the sentinel for InvalidInputError.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// OutsideGridError reports that a point is outside the grid.
type OutsideGridError struct{}

func (e *OutsideGridError) Error() string { return "the point is outside the grid" }

// Is matches the sentinel for OutsideGridError.
func (e *OutsideGridError) Is(target error) bool { return target == ErrOutsideGrid }

// OutOfRangeError reports that a computed result is not finite.
type OutOfRangeError struct{ Name string }

func (e *OutOfRangeError) Error() string {
	return fmt.Sprintf("%s is out of the range of the float type", e.Name)
}

// Is matches the sentinel for OutOfRangeError.
func (e *OutOfRangeError) Is(target error) bool { return target == ErrOutOfRange }
