package sampling

import (
	"math"
	"slices"
	"testing"

	"github.com/ricemath/ricemath-sampling-rust/go/internal/fixture"
)

func aliasBuffers(n int) ([]uint64, []uint32, []uint32) {
	return make([]uint64, n), make([]uint32, n), make([]uint32, n)
}

func aliasOutput(total uint64, threshold []uint64, alias []uint32) []uint64 {
	out := append([]uint64{total}, threshold...)
	for _, a := range alias {
		out = append(out, uint64(a))
	}
	return out
}

func TestAliasBuildAliasSampleReplay(t *testing.T) {
	for _, name := range []string{"alias_build", "alias_sample"} {
		report := replayInts(t.Errorf, name, func(v string, args []string) ([]uint64, error) {
			weights := make([]uint64, len(args))
			for i, arg := range args {
				weights[i] = integer(arg)
			}
			threshold, alias, work := aliasBuffers(len(weights))
			total, err := AliasBuild(weights, threshold, alias, work)
			if name == "alias_build" || err != nil {
				return aliasOutput(total, threshold, alias), err
			}
			last, err := sampleAt(v, func(r RandomSource) (int, error) { return AliasSample(threshold, alias, total, r) })
			return []uint64{uint64(last)}, err
		})
		checkReport(t, report, choose(name == "alias_build", 11, 48), choose(name == "alias_build", 3, 0), 0)
	}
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
