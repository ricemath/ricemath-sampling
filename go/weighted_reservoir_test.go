package sampling

import (
	"math"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func weightedReplay[T Float](t *testing.T) {
	t.Helper()
	report := replayInts(t.Errorf, "weighted_reservoir_offer", func(v string, a []string) ([]uint64, error) {
		r, _ := seeded(v)
		k := 0
		for _, p := range strings.Split(v, "/") {
			if strings.HasPrefix(p, "k") {
				k = indexNumber(p[1:])
			}
		}
		items, keys, n := make([]uint64, k), make([]T, k), 0
		for i, w := range a {
			if err := WeightedReservoirOffer(items, keys, &n, uint64(i), T(number(w)), r); err != nil {
				return nil, err
			}
		}
		return items[:n], nil
	})
	t.Logf("weighted_reservoir_offer f%d: %+v", digits[T](), report)
	if report.Rows != 42 || report.ErrorRows != 2 {
		t.Fatal(report)
	}
}

// Given integer fixture rows, when weighted offers replay, then both precisions match.
func TestWeightedReservoirOfferReplay(t *testing.T) {
	weightedReplay[float64](t)
	weightedReplay[float32](t)
}

func weightedFrequency[T Float](t *testing.T) {
	t.Helper()
	var counts [4]int
	for seed := uint64(0); seed < 50000; seed++ {
		items, keys, n := make([]uint64, 1), make([]T, 1), 0
		r := &splitMix64{seed}
		for i := range 4 {
			if err := WeightedReservoirOffer(items, keys, &n, uint64(i), T(i+1), r); err != nil {
				t.Fatal(err)
			}
		}
		counts[items[0]]++
	}
	for i, count := range counts {
		p := float64(i+1) / 10
		if math.Abs(float64(count)-50000*p) > 5*math.Sqrt(50000*p*(1-p)) {
			t.Fatal(counts)
		}
	}
}

// Given positive weights, when capacity is one, then retention follows relative weights.
func TestWeightedReservoirOfferWeightedFrequency(t *testing.T) {
	weightedFrequency[float64](t)
	weightedFrequency[float32](t)
}

// Given zero weights and a bounded reservoir, when offered, then zero draws nothing and entries stay unique.
func TestWeightedReservoirOfferZeroWeightUniqueAndBounded(t *testing.T) {
	r := &bernoulliSource{source: &splitMix64{8}}
	items, keys, n := make([]uint64, 3), make([]float64, 3), 0
	for i, w := range []float64{0, 1, 0, 2, 3, 0} {
		before := r.words
		if err := WeightedReservoirOffer(items, keys, &n, uint64(i), w, r); err != nil {
			t.Fatal(err)
		}
		if n > 3 || (w <= 0 && r.words != before) {
			t.Fatal(n, r.words)
		}
		for j, x := range items[:n] {
			for _, y := range items[:j] {
				if x == y {
					t.Fatal(items)
				}
			}
		}
	}
	if n != 3 {
		t.Fatal(n)
	}
}

// Given invalid arguments, when offered, then validation order, names and state match Rust.
func TestWeightedReservoirOfferInvalidInputsNameArgument(t *testing.T) {
	for _, tc := range []struct {
		items, keys, n int
		w              float64
		name           string
	}{{0, 0, 0, -1, "items"}, {1, 0, 2, -1, "keys"}, {1, 1, 2, -1, "len"}, {1, 1, -1, 1, "len"}, {1, 1, 0, math.NaN(), "weight"}, {1, 1, 0, -1, "weight"}, {1, 1, 0, math.Inf(1), "weight"}, {1, 1, 0, math.Inf(-1), "weight"}} {
		r := &bernoulliSource{source: &splitMix64{}}
		items, keys, n := make([]uint64, tc.items), make([]float64, tc.keys), tc.n
		requireNamed(t, WeightedReservoirOffer(items, keys, &n, 1, tc.w, r), tc.name)
		if n != tc.n || r.words != 0 {
			t.Fatal("invalid offer changed state")
		}
	}
}

// Given public Rust modules, when their function set changes, then every function must have a Go port.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"alias_build": AliasBuild, "alias_sample": AliasSample, "alias_weights_from_float": AliasWeightsFromFloat[float64], "alias_build_float": AliasBuildFloat[float64],
		"bernoulli": Bernoulli[float64], "bernoulli_ratio": BernoulliRatio, "geometric": Geometric[float64], "poisson": Poisson[float64], "binomial": Binomial[float64], "hypergeometric": Hypergeometric, "multinomial": Multinomial[float64],
		"gamma": Gamma[float64], "beta": Beta[float64], "chi_squared": ChiSquared[float64], "student_t": StudentT[float64], "dirichlet": Dirichlet[float64], "fisher_f": FisherF[float64],
		"exponential": Exponential[float64], "weibull": Weibull[float64], "gumbel": Gumbel[float64], "logistic": Logistic[float64], "cauchy": Cauchy[float64], "pareto": Pareto[float64],
		"standard_normal": StandardNormal[float64], "normal": Normal[float64], "normal_tail": NormalTail[float64], "normal_truncated": NormalTruncated[float64], "normal_between": NormalBetween[float64], "cholesky_lower": CholeskyLower[float64], "multivariate_normal": MultivariateNormal[float64], "unit_sphere": UnitSphere[float64], "unit_ball": UnitBall[float64],
		"uniform_open": UniformOpen[float64], "uniform_fine": UniformFine[float64], "uniform_below": UniformBelow, "shuffle": Shuffle[uint64],
		"stratified": Stratified[float64], "latin_hypercube": LatinHypercube[float64], "latin_hypercube_centred": LatinHypercubeCentred[float64], "jittered_grid": JitteredGrid[float64],
		"choose_sorted": ChooseSorted, "reservoir_offer": ReservoirOffer, "reservoir_skip_start": ReservoirSkipStart[float64], "reservoir_skip_next": ReservoirSkipNext[float64], "weighted_reservoir_offer": WeightedReservoirOffer[float64],
	}
	re := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	seen := map[string]bool{}
	for _, module := range []string{"alias", "bernoulli", "gamma", "inversion", "normal", "stratified", "subset", "uniform", "weighted_reservoir"} {
		text := strings.SplitN(string(must(os.ReadFile(filepath.Clean("../src/"+module+".rs")))), "#[cfg(test)]", 2)[0]
		for _, match := range re.FindAllStringSubmatch(text, -1) {
			name := match[1]
			seen[name] = true
			if ports[name] == nil {
				t.Errorf("missing Go port for %s", name)
			}
		}
	}
	for name := range ports {
		if !seen[name] {
			t.Errorf("Go mapping without Rust function: %s", name)
		}
	}
	if len(ports) != 45 || len(seen) != 45 {
		t.Fatalf("ports=%d Rust=%d", len(ports), len(seen))
	}
}

// Given equal keys, when a full reservoir receives a tie, then it retains existing items.
func TestWeightedReservoirOfferTiesAndFirstMinimum(t *testing.T) {
	items, keys, n := []uint64{1, 2}, []float64{0, 0}, 0
	r := &fixedSource{word: ^uint64(0)}
	for item := uint64(1); item <= 3; item++ {
		if err := WeightedReservoirOffer(items, keys, &n, item, 1.0, r); err != nil {
			t.Fatal(err)
		}
	}
	if items[0] != 1 || items[1] != 2 {
		t.Fatal("tie replaced item", items)
	}
	keys[0], keys[1] = math.Inf(-1), math.Inf(-1)
	if err := WeightedReservoirOffer(items, keys, &n, 4, 1.0, r); err != nil {
		t.Fatal(err)
	}
	if items[0] != 4 || items[1] != 2 {
		t.Fatal("wrong minimum replaced", items)
	}
}
