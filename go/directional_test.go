package sampling

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func vonMisesReference(t *testing.T, k float64) float64 {
	t.Helper()
	for _, line := range strings.Split(string(repoFile(t, "tests/fixtures/von_mises.tsv")), "\n") {
		cols := strings.Split(line, "\t")
		if strings.HasPrefix(line, "#") || len(cols) < 3 {
			continue
		}
		if math.Abs(number(cols[1])-k) < 1e-12 {
			return number(cols[2])
		}
	}
	t.Fatalf("no reference row for k = %v", k)
	return 0
}

func TestVonMisesMeanCosMatchesReference(t *testing.T) {
	const n = 200000
	for _, k := range []float64{0, 0.3, 1, 5, 20} {
		src := &splitMix64{7}
		sum, sumSq := 0.0, 0.0
		for range n {
			x := must(VonMises(0.7, k, src))
			if !(x > -math.Pi && x <= math.Pi) {
				t.Fatalf("k %v: %v out of range", k, x)
			}
			c := math.Cos(x - 0.7)
			sum += c
			sumSq += c * c
		}
		mean := sum / n
		variance := (sumSq - n*mean*mean) / (n - 1)
		se := math.Sqrt(variance / n)
		if want := vonMisesReference(t, k); math.Abs(mean-want) > 5*se {
			t.Errorf("k %v: mean %v want %v se %v", k, mean, want, se)
		}
	}
}

func TestVonMisesInvalidInput(t *testing.T) {
	src := &splitMix64{1}
	for _, bad := range [][2]float64{{math.NaN(), 1}, {math.Inf(1), 1}, {0, -1}, {0, math.NaN()}, {0, 2e15}} {
		_, err := VonMises(bad[0], bad[1], src)
		var invalid *InvalidInputError
		if !errors.Is(err, ErrInvalidInput) || !errors.As(err, &invalid) {
			t.Fatalf("%v: got %v", bad, err)
		}
	}
	if _, err := VonMises[float32](0, -0.5, src); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("float32: %v", err)
	}
}

func TestVonMisesSameSeedSameBits(t *testing.T) {
	a, b := &splitMix64{1234}, &splitMix64{1234}
	for range 100 {
		if math.Float64bits(must(VonMises(0.5, 3.0, a))) != math.Float64bits(must(VonMises(0.5, 3.0, b))) {
			t.Fatal("different bits")
		}
	}
}
