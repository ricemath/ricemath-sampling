package sampling

import (
	"math"
	"math/big"
	"slices"
	"testing"

	"github.com/ricemath/ricemath-sampling-rust/go/internal/fixture"
)

func aliasBuffers(n int) ([]uint64, []uint32, []uint32) {
	return make([]uint64, n), make([]uint32, n), make([]uint32, n)
}

func builtAlias(weights []uint64) (uint64, []uint64, []uint32) {
	threshold, alias, work := aliasBuffers(len(weights))
	return must(AliasBuild(weights, threshold, alias, work)), threshold, alias
}

func aliasOutput(total uint64, threshold []uint64, alias []uint32) []uint64 {
	out := append([]uint64{total}, threshold...)
	for _, a := range alias {
		out = append(out, uint64(a))
	}
	return out
}

func TestAliasBuildAliasSampleReplay(t *testing.T) {
	checkReport(t, replayInts(t.Errorf, "alias_build", func(_ string, a []string) ([]uint64, error) {
		weights := make([]uint64, len(a))
		for i, s := range a {
			weights[i] = integer(s)
		}
		threshold, alias, work := aliasBuffers(len(a))
		total, err := AliasBuild(weights, threshold, alias, work)
		return aliasOutput(total, threshold, alias), err
	}), 11, 3, 0)
	checkReport(t, replayInts(t.Errorf, "alias_sample", func(v string, a []string) ([]uint64, error) {
		weights := make([]uint64, len(a))
		for i, s := range a {
			weights[i] = integer(s)
		}
		total, threshold, alias := builtAlias(weights)
		last, err := sampleAt(v, func(r RandomSource) (int, error) { return AliasSample(threshold, alias, total, r) })
		if last < 0 {
			t.Fatal("negative alias index")
			return nil, err
		}
		return []uint64{uint64(last)}, err
	}), 48, 0, 0)
}

func checkAliasFloatRow[T Float](t *testing.T, row []string) {
	weights := parseList(row[2], func(s string) T { return T(number(s)) })
	scaled := make([]uint64, len(weights))
	threshold, alias, work := aliasBuffers(len(weights))
	var out []uint64
	var err error
	if row[0] == "alias_weights_from_float" {
		var lost uint32
		lost, err = AliasWeightsFromFloat(weights, scaled)
		out = append([]uint64{uint64(lost)}, scaled...)
	} else {
		var total uint64
		total, err = AliasBuildFloat(weights, scaled, threshold, alias, work)
		out = aliasOutput(total, threshold, alias)
	}
	if row[3] != "-" {
		require(t, errorMatches(row[3], err), row, err)
		return
	}
	require(t, err == nil && slices.Equal(out, parseList(row[4], integer)), row, out, err)
}

func TestAliasWeightsFromFloatAliasBuildFloatFixtures(t *testing.T) {
	table, err := fixture.Read("../tests/data/alias_float.tsv")
	if err != nil {
		t.Fatal(err)
	}
	require(t, len(table.Rows) == 52, len(table.Rows))
	for _, row := range table.Rows {
		if row[1] == "f32" {
			checkAliasFloatRow[float32](t, row)
		} else {
			checkAliasFloatRow[float64](t, row)
		}
	}
	t.Logf("alias float replay: %d rows", len(table.Rows))
	scaled := make([]uint64, 2)
	threshold, alias, work := aliasBuffers(2)
	require(t, must(AliasWeightsFromFloat([]float64{0.5, 0.25}, scaled)) == 0 && slices.Equal(scaled, []uint64{1 << 63, 1 << 62}), scaled)
	require(t, must(AliasBuildFloat([]float64{0.5, 0.25}, scaled, threshold, alias, work)) == 1<<63|1<<62, "total")
}

func TestAliasTableProbabilitiesMatchWeights(t *testing.T) {
	for n := 1; n <= 40; n++ {
		source := &splitMix64{uint64(n)}
		weights := make([]uint64, n)
		for i := range weights {
			weights[i] = source.NextU64() % 64
		}
		if n == 1 {
			weights[0] = max(weights[0], 1)
		} else {
			weights[0] = 0
			weights[n-1] = 1000003
		}
		checkAliasMass(t, weights)
	}
	checkAliasMass(t, []uint64{0, 1, math.MaxUint64 - 1})
	checkAliasMass(t, []uint64{math.MaxUint64 - 2, 1, 1})
}

func checkAliasMass(t *testing.T, weights []uint64) {
	total, threshold, alias := builtAlias(weights)
	for i, w := range weights {
		mass := new(big.Int).SetUint64(threshold[i])
		for j, a := range alias {
			if j != i && int(a) == i {
				mass.Add(mass, new(big.Int).SetUint64(total-threshold[j]))
			}
		}
		want := new(big.Int).Mul(new(big.Int).SetUint64(w), big.NewInt(int64(len(weights))))
		require(t, mass.Cmp(want) == 0, weights, i, mass, want)
	}
}

func aliasFrequencies(t *testing.T, threshold []uint64, alias []uint32, total uint64, p []float64) {
	source := &splitMix64{19}
	counts := make([]int, len(p))
	for range 100000 {
		counts[must(AliasSample(threshold, alias, total, source))]++
	}
	for i, prob := range p {
		require(t, math.Abs(float64(counts[i])-100000*prob) < 5*math.Sqrt(100000*prob*(1-prob)), i, counts)
	}
}

func TestAliasZeroWeightsAndFrequencies(t *testing.T) {
	weights := []uint64{0, 4, 0, 1, 0, 9}
	total, threshold, alias := builtAlias(weights)
	source := &splitMix64{11}
	for range 10000 {
		require(t, weights[must(AliasSample(threshold, alias, total, source))] > 0, "zero weight")
	}
	total, threshold, alias = builtAlias([]uint64{1, 2, 3, 4})
	aliasFrequencies(t, threshold, alias, total, []float64{0.1, 0.2, 0.3, 0.4})
}

func TestAliasBuildFloatFrequenciesAndPowerOfTwoScaling(t *testing.T) {
	scaled := make([]uint64, 3)
	threshold, alias, work := aliasBuffers(3)
	total := must(AliasBuildFloat([]float64{0.1, 0.2, 0.7}, scaled, threshold, alias, work))
	scaled2 := make([]uint64, 3)
	threshold2, alias2, work2 := aliasBuffers(3)
	total2 := must(AliasBuildFloat([]float64{1.6, 3.2, 11.2}, scaled2, threshold2, alias2, work2))
	require(t, total == total2 && slices.Equal(scaled, scaled2) && slices.Equal(threshold, threshold2) && slices.Equal(alias, alias2), "scaling")
	aliasFrequencies(t, threshold, alias, total, []float64{0.1, 0.2, 0.7})
}

func TestAliasInputErrorsNameTheArgument(t *testing.T) {
	for _, tc := range []struct {
		w    []uint64
		lens [3]int
		name string
	}{
		{nil, [3]int{}, "weights"},
		{[]uint64{0, 0}, [3]int{2, 2, 2}, "weights"},
		{[]uint64{math.MaxUint64, 1}, [3]int{2, 2, 2}, "weights"},
		{[]uint64{1, 2}, [3]int{1, 2, 2}, "threshold"},
		{[]uint64{1, 2}, [3]int{3, 2, 2}, "threshold"},
		{[]uint64{1, 2}, [3]int{2, 1, 2}, "alias"},
		{[]uint64{1, 2}, [3]int{2, 2, 1}, "work"},
	} {
		_, err := AliasBuild(tc.w, make([]uint64, tc.lens[0]), make([]uint32, tc.lens[1]), make([]uint32, tc.lens[2]))
		require(t, errorMatches("InvalidInput:"+tc.name, err), err)
	}
	r := &constantSource{}
	for _, tc := range []struct {
		threshold []uint64
		alias     []uint32
		total     uint64
		name      string
	}{
		{nil, nil, 1, "threshold"}, {[]uint64{1}, nil, 1, "alias"}, {[]uint64{1}, []uint32{0}, 0, "total"},
	} {
		_, err := AliasSample(tc.threshold, tc.alias, tc.total, r)
		require(t, errorMatches("InvalidInput:"+tc.name, err), err)
	}
	require(t, r.calls == 0, r.calls)
	_, err := AliasSample([]uint64{0, 0}, []uint32{7, 7}, 1, r)
	require(t, errorMatches("InvalidInput:alias", err) && r.calls == 2, err, r.calls)
	once := &constantSource{}
	require(t, must(AliasSample([]uint64{1}, []uint32{0}, 1, once)) == 0 && once.calls == 2, "two draws")
	for _, tc := range []struct {
		w    []float64
		n    int
		name string
	}{
		{nil, 0, "weights"}, {[]float64{math.NaN()}, 0, "scaled"}, {[]float64{math.NaN()}, 1, "weights"}, {[]float64{-1}, 1, "weights"}, {[]float64{math.Inf(1)}, 1, "weights"}, {[]float64{0}, 1, "weights"},
	} {
		_, err := AliasWeightsFromFloat(tc.w, make([]uint64, tc.n))
		require(t, errorMatches("InvalidInput:"+tc.name, err), err)
	}
}
