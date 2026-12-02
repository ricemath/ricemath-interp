package interp

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-interp-rust/go/internal/fixture"
)

func TestModule(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	check(t, !(!strings.Contains(string(data), `version = "`+Version+`"`)), "version differs from Rust")
	data, err = os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	check(t, !(string(data) != "module github.com/ricemath/ricemath-interp-rust/go\n\ngo 1.24\n"), "module configuration")
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatal("unexpected go.sum", err)
	}
}

func TestErrors(t *testing.T) {
	cases := []struct {
		err, sentinel error
		text          string
	}{
		{&TooFewPointsError{"x", 1, 2}, ErrTooFewPoints, "grid x has 1 points, needs at least 2"},
		{&NotIncreasingError{"y", 3}, ErrNotIncreasing, "grid y is not strictly increasing at index 3"},
		{&NotFiniteError{"z", 4}, ErrNotFinite, "z[4] is not finite"},
		{&LengthMismatchError{"d", 5, 4}, ErrLengthMismatch, "d has length 4, expected 5"},
		{&BufferTooShortError{"work", 8, 2}, ErrBufferTooShort, "work has length 2, needs at least 8"},
		{&InvalidInputError{"t", "must be finite"}, ErrInvalidInput, "invalid input t: must be finite"},
		{&OutsideGridError{}, ErrOutsideGrid, "the point is outside the grid"},
		{&OutOfRangeError{"d"}, ErrOutOfRange, "d is out of the range of the float type"},
	}
	for _, c := range cases {
		if c.err.Error() != c.text {
			t.Errorf("%T: %s", c.err, c.err)
		}
		wrapped := fmt.Errorf("context: %w", c.err)
		for _, other := range cases {
			if errors.Is(wrapped, other.sentinel) != (c.sentinel == other.sentinel) {
				t.Errorf("%T sentinel %v", c.err, other.sentinel)
			}
		}
		target := reflect.New(reflect.TypeOf(c.err))
		if !errors.As(wrapped, target.Interface()) || !reflect.DeepEqual(target.Elem().Interface(), c.err) {
			t.Errorf("%T fields lost", c.err)
		}
	}
}

func TestFixtureTables(t *testing.T) {
	for _, c := range []struct {
		name    string
		rows    int
		columns string
	}{
		{"grid2d", 280, "item case x y z ext px py error value dx dy s0 sx sy k"},
		{"integrals", 624, "item case x y extra ext a b error integral scale k"},
		{"points", 1939, "item case x y extra ext t error value d1 d2 s0 s1 s2 k"},
		{"slopes", 135, "item case x y extra error slopes scale k"},
	} {
		for _, suffix := range []string{"", "_f32"} {
			table, err := fixture.Read("../tests/fixtures/" + c.name + suffix + ".tsv")
			if err != nil {
				t.Fatal(err)
			}
			rows := c.rows
			if c.name == "integrals" && suffix != "" {
				rows = 540
			}
			if len(table.Rows) != rows || !reflect.DeepEqual(table.Columns, strings.Fields(c.columns)) {
				t.Fatalf("%s%s: %d rows, %v", c.name, suffix, len(table.Rows), table.Columns)
			}
			for i, col := range table.Columns {
				if table.Col(col) != i {
					t.Fatal(col)
				}
			}
			check(t, !(table.Col("absent") != -1), "absent column")
		}
	}
}

func TestFixtureFailuresAndNumbers(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, data := range []string{"a\tb\nonly\n", "a\n1\t2\n", "# no header\n"} {
		if err := os.WriteFile(path, []byte(data), 0o600); err != nil {
			t.Fatal(err)
		}
		check(t, !(_, err := fixture.Read(path); err == nil), "accepted invalid table")
	}
	check(t, !(_, err := fixture.Read(path + ".absent"); err == nil), "missing file")
	for _, field := range []string{"nan", "inf", "-inf", "1.25", "-"} {
		v, ok, err := fixture.Float(field)
		if err != nil || ok != (field != "-") {
			t.Fatal(field, err)
		}
		if field == "nan" && !math.IsNaN(v) || field == "inf" && !math.IsInf(v, 1) || field == "-inf" && !math.IsInf(v, -1) || field == "1.25" && v != 1.25 {
			t.Fatal(field, v)
		}
	}
	check(t, !(_, _, err := fixture.Float("bad"); err == nil), "invalid float")
	if v, err := fixture.Floats("1;2", ";"); err != nil || !reflect.DeepEqual(v, []float64{1, 2}) {
		t.Fatal(v, err)
	}
	if v, err := fixture.Floats("-", ","); err != nil || len(v) != 0 {
		t.Fatal(v, err)
	}
	for _, field := range []string{"1,bad", "1,-"} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatal("invalid list", field)
		}
	}
}

func check(t *testing.T, ok bool, message string) {
 t.Helper()
 if !ok { t.Fatal(message) }
}
