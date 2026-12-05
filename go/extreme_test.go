package extreme

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-extreme-rust/go/internal/fixture"
)

func TestModuleAndVersion(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil || !strings.Contains(string(data), "\nversion = \""+Version+"\"\n") {
		t.Fatalf("Cargo version mismatch: %v", err)
	}
	data, err = os.ReadFile("go.mod")
	if err != nil || string(data) != "module github.com/ricemath/ricemath-extreme-rust/go\n\ngo 1.24\n" {
		t.Fatalf("unexpected go.mod: %s (%v)", data, err)
	}
	if _, err = os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum must be absent: %v", err)
	}
}

func TestErrors(t *testing.T) {
	cases := []struct {
		err  error
		text string
	}{
		{&InvalidInputError{Name: "scale", Reason: "must be positive"}, "invalid input scale: must be positive"},
		{&NoValueError{Reason: "outside support"}, "no value: outside support"},
		{&NoConvergenceError{Reason: "step limit"}, "no convergence: step limit"},
	}
	sentinels := []error{ErrInvalidInput, ErrNoValue, ErrNoConvergence}
	for i, tc := range cases {
		t.Run(tc.text, func(t *testing.T) {
			wrapped := fmt.Errorf("wrapped: %w", tc.err)
			if tc.err.Error() != tc.text {
				t.Fatalf("error text: %q", tc.err.Error())
			}
			for j, sentinel := range sentinels {
				if errors.Is(wrapped, sentinel) != (i == j) {
					t.Errorf("sentinel %d matched incorrectly", j)
				}
			}
			var invalid *InvalidInputError
			var noValue *NoValueError
			var noConvergence *NoConvergenceError
			matches := []bool{errors.As(wrapped, &invalid), errors.As(wrapped, &noValue), errors.As(wrapped, &noConvergence)}
			values := []error{invalid, noValue, noConvergence}
			if !matches[i] || !reflect.DeepEqual(values[i], tc.err) || errors.Is(wrapped, nil) {
				t.Fatal("typed error fields or identity lost")
			}
		})
	}
}

func TestFixtureTables(t *testing.T) {
	for _, tc := range []struct {
		name, columns string
		rows          int
	}{
		{"samples.tsv", "sample index value", 1748},
		{"values.tsv", "function variant a1 a2 a3 a4 a5 error o o_dec scale k x", 6851},
		{"values_f32.tsv", "function variant a1 a2 a3 a4 a5 error o o_dec scale k x", 6788},
	} {
		t.Run(tc.name, func(t *testing.T) {
			table, err := fixture.Read("../tests/fixtures/" + tc.name)
			if err != nil {
				t.Fatal(err)
			}
			if len(table.Rows) != tc.rows || !reflect.DeepEqual(table.Columns, strings.Fields(tc.columns)) {
				t.Fatalf("rows=%d columns=%v", len(table.Rows), table.Columns)
			}
			for i, name := range table.Columns {
				if table.Col(name) != i {
					t.Errorf("column %s", name)
				}
			}
			if table.Col("absent") != -1 {
				t.Fatal("absent column found")
			}
		})
	}
}

func TestFixtureReadErrors(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, content := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n", "# only a comment\n"} {
		if err := os.WriteFile(path, []byte(content), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted malformed table %q", content)
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "missing")); err == nil {
		t.Fatal("accepted missing file")
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"-", "nan", "inf", "-inf", "1.25", "bad"} {
		v, ok, err := fixture.Float(field)
		if ok != (field != "-" && field != "bad") || (err != nil) != (field == "bad") {
			t.Fatalf("Float(%q): %v %v %v", field, v, ok, err)
		}
		if (field == "nan" && !math.IsNaN(v)) || (field == "inf" && !math.IsInf(v, 1)) ||
			(field == "-inf" && !math.IsInf(v, -1)) || (field == "1.25" && v != 1.25) {
			t.Fatalf("Float(%q) = %v", field, v)
		}
	}
	values, err := fixture.Floats("1.25,-2", ",")
	if err != nil || !reflect.DeepEqual(values, []float64{1.25, -2}) {
		t.Fatalf("list: %v %v", values, err)
	}
	if values, err = fixture.Floats("-", ","); err != nil || len(values) != 0 {
		t.Fatalf("absent list: %v %v", values, err)
	}
	if _, err = fixture.Floats("1,bad", ","); err == nil {
		t.Fatal("accepted bad number in list")
	}
}
