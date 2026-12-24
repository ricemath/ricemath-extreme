package extreme

import (
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

const referenceTable = "../tests/data/uncertain_reference.tsv"

// referenceFns maps a reference row name to the plain and uncertain Go calls.
func referenceFns() map[string]distCase {
	m := map[string]distCase{}
	for _, c := range distCases() {
		var b strings.Builder
		for i, r := range c.name {
			if i > 0 && r >= 'A' && r <= 'Z' {
				b.WriteByte('_')
			}
			b.WriteRune(r)
		}
		m[strings.ToLower(b.String())] = c
	}
	return m
}

// Scenario: Reference table replay.
func TestUncertainReferenceReplay(t *testing.T) {
	raw, err := os.ReadFile(referenceTable)
	if err != nil {
		t.Fatal(err)
	}
	fns := referenceFns()
	rows := 0
	for _, line := range strings.Split(string(raw), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		f := strings.Split(line, "\t")
		c, ok := fns[f[0]]
		if !ok || len(f) != 9 {
			continue
		}
		checkReferenceRow(t, line, f, c)
		rows++
	}
	if rows < 100 {
		t.Fatalf("only %d reference rows replayed", rows)
	}
}

// checkReferenceRow replays one table row against the plain and uncertain calls.
func checkReferenceRow(t *testing.T, line string, f []string, c distCase) {
	t.Helper()
	{
		v := make([]float64, 8)
		for i := range v {
			x, err := strconv.ParseFloat(f[i+1], 64)
			if err != nil {
				t.Fatalf("%s: %v", line, err)
			}
			v[i] = x
		}
		in, want := v[:4], v[4:]
		sd := []float64{0.01, 0.02, 0.03, 0.005}
		ms := make([]Measured, 4)
		for i := range ms {
			ms[i] = Measured{Value: in[i], StdDev: sd[i]}
		}
		plain, perr := c.plain(in[0], in[1], in[2], in[3])
		if perr != nil {
			t.Fatalf("%s: plain call: %v", line, perr)
		}
		r, uerr := c.u(ms[0], ms[1], ms[2], ms[3])
		if uerr != nil || r.Err != nil {
			t.Fatalf("%s: %v %v", line, uerr, r.Err)
		}
		if r.Value != plain && !(math.IsNaN(r.Value) && math.IsNaN(plain)) {
			t.Errorf("%s: value %v want plain %v", line, r.Value, plain)
		}
		if len(r.Gradient) != 4 {
			t.Fatalf("%s: gradient length %d", line, len(r.Gradient))
		}
		var s2 float64
		for i, w := range want {
			tol := 1e-9*math.Max(math.Abs(w), 1e-6) + 1e-14
			if math.Abs(r.Gradient[i]-w) > tol {
				t.Errorf("%s: d%d got %v want %v", f[0], i, r.Gradient[i], w)
			}
			s2 += w * w * sd[i] * sd[i]
		}
		if math.Abs(r.StdDev-math.Sqrt(s2)) > 1e-6*math.Sqrt(s2)+1e-14 && r.Warning == nil {
			t.Errorf("%s: std_dev %v want %v", f[0], r.StdDev, math.Sqrt(s2))
		}
	}
}

// Scenario: Reference fixture integrity.
func TestUncertainReferenceReadsCanonicalTable(t *testing.T) {
	if _, err := os.Stat("testdata/uncertain_reference.tsv"); err == nil {
		a, _ := os.ReadFile("testdata/uncertain_reference.tsv")
		b, _ := os.ReadFile(referenceTable)
		if string(a) != string(b) {
			t.Fatal("copy differs from the canonical table")
		}
	}
	if _, err := os.Stat(referenceTable); err != nil {
		t.Fatal(err)
	}
}
