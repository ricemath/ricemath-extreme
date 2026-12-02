package extreme

import "testing"

func TestGevPdfBase(t *testing.T) {
	v, err := GevPdf(0.0, 0.0, 1.0, 0.0)
	if err != nil || v <= 0 { t.Fatalf("density: %v %v", v, err) }
}
