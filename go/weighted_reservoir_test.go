package sampling

import (
	"io/fs"
	"maps"
	"regexp"
	"slices"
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
	requireSampling(t, report.Rows == 42 && report.ErrorRows == 2, report)
}

// Given integer fixture rows, when weighted offers replay, then both precisions match.
func TestWeightedReservoirOfferReplay(t *testing.T) {
	weightedReplay[float64](t)
	weightedReplay[float32](t)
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
		"stratified": Stratified[float64], "latin_hypercube": LatinHypercube[float64], "latin_hypercube_centered": LatinHypercubeCentred[float64], "jittered_grid": JitteredGrid[float64],
		"von_mises":     VonMises[float64],
		"choose_sorted": ChooseSorted, "reservoir_offer": ReservoirOffer, "reservoir_skip_start": ReservoirSkipStart[float64], "reservoir_skip_next": ReservoirSkipNext[float64], "weighted_reservoir_offer": WeightedReservoirOffer[float64],
	}
	re := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	seen := map[string]bool{}
	for _, module := range []string{"alias", "bernoulli", "directional", "gamma", "inversion", "normal", "stratified", "subset", "uniform", "weighted_reservoir"} {
		text := strings.SplitN(string(must(fs.ReadFile(repoDir(t, "src"), module+".rs"))), "#[cfg(test)]", 2)[0]
		for _, match := range re.FindAllStringSubmatch(text, -1) {
			name := strings.Replace(match[1], deprecatedCenteredName, "latin_hypercube_centered", 1)
			if strings.HasPrefix(name, "latin_hypercube_centered_f") {
				continue
			}
			seen[name] = true
		}
	}
	requireSampling(t, slices.Equal(slices.Sorted(maps.Keys(ports)), slices.Sorted(maps.Keys(seen))), "Rust and Go function sets differ", seen)
}
