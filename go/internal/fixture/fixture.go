// Package fixture reads the tab-separated reference files of tests/fixtures for the tests.
package fixture

import (
	"errors"
	"fmt"
	"os"
	"slices"
	"strconv"
	"strings"
)

// Table is one fixture file: the column names and the data rows.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read reads a fixture file. It skips the lines that start with '#', takes the first other
// line as the column names and refuses a row with another number of fields.
func Read(path string) (*Table, error) {
	text, err := os.ReadFile(path) //nolint:gosec // the tests name the fixture file
	if err != nil {
		return nil, err
	}
	var t Table
	lines := strings.Split(strings.TrimSuffix(string(text), "\n"), "\n")
	for n, line := range lines {
		line = strings.TrimSuffix(line, "\r")
		if strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(line, "\t")
		switch {
		case t.Columns == nil && line != "":
			t.Columns = fields
		case len(fields) != len(t.Columns):
			return nil, fmt.Errorf("%s: line %d: bad row %q", path, n+1, line)
		default:
			t.Rows = append(t.Rows, fields)
		}
	}
	if t.Columns == nil {
		return nil, errors.New(path + ": no column line")
	}
	return &t, nil
}

// Col returns the index of a column, or -1 if it is absent.
func (t *Table) Col(name string) int { return slices.Index(t.Columns, name) }

// Float parses a number field. The field "-" is no value (ok is false, no error); "nan",
// "inf" and "-inf" are numbers.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	if err != nil {
		return 0, false, err
	}
	return v, true, nil
}
