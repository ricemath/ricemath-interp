// Package fixture reads the shared tab-separated oracle fixtures.
package fixture

import (
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
)

// Table holds the header and rows of a fixture.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read skips comments, reads a header, and checks every row's field count.
func Read(path string) (*Table, error) {
	data, err := fs.ReadFile(os.DirFS(filepath.Dir(path)), filepath.Base(path))
	if err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	return Parse(data)
}

// Parse reads the text of a fixture file, as Read does.
func Parse(data []byte) (*Table, error) {
	table := &Table{}
	for _, line := range strings.Split(strings.TrimSuffix(string(data), "\n"), "\n") {
		line = strings.TrimSuffix(line, "\r")
		if strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(line, "\t")
		if table.Columns == nil {
			table.Columns = fields
			continue
		}
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("fixture row has %d fields, expected %d", len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	if table.Columns == nil || len(data) == 0 {
		return nil, fmt.Errorf("fixture has no header")
	}
	return table, nil
}

// Col returns the index of a named column, or -1 when absent.
func (t *Table) Col(name string) int {
	return slices.Index(t.Columns, name)
}

// Float parses a number; a dash indicates an absent value.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	if err != nil {
		return 0, false, fmt.Errorf("parse fixture float: %w", err)
	}
	return v, true, nil
}

// Floats parses a separated list; a dash indicates an absent list.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, len(fields))
	for i, part := range fields {
		v, ok, err := Float(part)
		if err != nil {
			return nil, err
		}
		if !ok {
			return nil, fmt.Errorf("absent number in fixture list")
		}
		values[i] = v
	}
	return values, nil
}
