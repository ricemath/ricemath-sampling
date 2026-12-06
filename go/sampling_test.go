package sampling

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-sampling-rust/go/internal/fixture"
)

func TestModule(t *testing.T) {
	cargo, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(cargo), "\nversion = \""+Version+"\"\n") {
		t.Fatal("version differs from Cargo.toml")
	}
	mod, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(mod) != "module github.com/ricemath/ricemath-sampling-rust/go\n\ngo 1.24\n" {
		t.Fatalf("unexpected go.mod: %s", mod)
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum: %v", err)
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "scale", Reason: "must be positive"}
	noValue := &NoValueError{Reason: "overflow"}
	noConvergence := &NoConvergenceError{Reason: "round limit"}
	cases := []struct {
		err      error
		text     string
		sentinel error
	}{
		{invalid, "invalid input scale: must be positive", ErrInvalidInput},
		{noValue, "no value: overflow", ErrNoValue},
		{noConvergence, "no convergence: round limit", ErrNoConvergence},
	}
	for _, tc := range cases {
		if tc.err.Error() != tc.text {
			t.Fatalf("error text: %q", tc.err)
		}
		wrapped := fmt.Errorf("sample: %w", tc.err)
		for _, target := range []error{ErrInvalidInput, ErrNoValue, ErrNoConvergence} {
			if errors.Is(wrapped, target) != errors.Is(target, tc.sentinel) {
				t.Fatalf("Is(%v, %v)", wrapped, target)
			}
		}
		if errors.Is(wrapped, nil) {
			t.Fatal("matched nil")
		}
	}
	var gotInvalid *InvalidInputError
	var gotValue *NoValueError
	var gotConvergence *NoConvergenceError
	if !errors.As(fmt.Errorf("sample: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("InvalidInput fields")
	}
	if !errors.As(fmt.Errorf("sample: %w", noValue), &gotValue) || *gotValue != *noValue {
		t.Fatal("NoValue fields")
	}
	if !errors.As(fmt.Errorf("sample: %w", noConvergence), &gotConvergence) || *gotConvergence != *noConvergence {
		t.Fatal("NoConvergence fields")
	}
}

func TestFixtureTables(t *testing.T) {
	for _, tc := range []struct {
		name    string
		rows    int
		columns string
	}{
		{"integers.tsv", 502, "function variant args error o"},
		{"values.tsv", 1105, "function variant args error o o_dec scale k x"},
		{"values_f32.tsv", 1090, "function variant args error o o_dec scale k x"},
	} {
		t.Run(tc.name, func(t *testing.T) {
			table, err := fixture.Read(filepath.Join("..", "tests", "fixtures", tc.name))
			if err != nil {
				t.Fatal(err)
			}
			if len(table.Rows) != tc.rows || !reflect.DeepEqual(table.Columns, strings.Fields(tc.columns)) {
				t.Fatalf("rows=%d columns=%v", len(table.Rows), table.Columns)
			}
			for i, name := range table.Columns {
				if table.Col(name) != i {
					t.Fatalf("column %s", name)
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
	for _, text := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n", "# no header\n"} {
		if err := os.WriteFile(path, []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted %q", text)
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "absent")); err == nil {
		t.Fatal("missing file accepted")
	}
}

func TestFixtureFloats(t *testing.T) {
	for _, field := range []string{"nan", "inf", "-inf", "1.25", "-", "invalid"} {
		v, ok, err := fixture.Float(field)
		switch field {
		case "-":
			if ok || err != nil {
				t.Fatal("missing value")
			}
		case "invalid":
			if err == nil {
				t.Fatal("invalid float accepted")
			}
		case "nan":
			if !ok || err != nil || !math.IsNaN(v) {
				t.Fatal("nan")
			}
		case "inf", "-inf":
			if !ok || err != nil || !math.IsInf(v, 0) || math.Signbit(v) != strings.HasPrefix(field, "-") {
				t.Fatal("inf")
			}
		default:
			if !ok || err != nil || v != 1.25 {
				t.Fatal("finite float")
			}
		}
	}
}

func TestFixtureFloatLists(t *testing.T) {
	values, err := fixture.Floats("1.25;2.5", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{1.25, 2.5}) {
		t.Fatalf("list: %v, %v", values, err)
	}
	if values, err := fixture.Floats("-", ","); err != nil || len(values) != 0 {
		t.Fatal("missing list")
	}
	for _, field := range []string{"bad,2", "1,-"} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatalf("invalid list %q", field)
		}
	}
}
