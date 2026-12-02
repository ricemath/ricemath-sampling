package sampling

import (
	"math"
	"strings"
	"testing"
)

func gammaDraws[T Float]() []func(RandomSource) (T, error) {
	return []func(RandomSource) (T, error){
		func(r RandomSource) (T, error) { return Gamma(T(5), T(1), r) },
		func(r RandomSource) (T, error) { return Beta(T(2), T(5), r) },
		func(r RandomSource) (T, error) { return ChiSquared(T(3), r) },
		func(r RandomSource) (T, error) { return StudentT(T(5), r) },
	}
}

func replayGamma[T Float](t *testing.T) {
	total := 0
	for _, tc := range []struct {
		name            string
		rows, errors, x int
		draw            func([]T, RandomSource) (T, error)
	}{
		{"gamma", 99, 3, 96, func(a []T, r RandomSource) (T, error) { return Gamma(a[0], a[1], r) }},
		{"beta", 66, 2, 64, func(a []T, r RandomSource) (T, error) { return Beta(a[0], a[1], r) }},
		{"chi_squared", 65, 1, 64, func(a []T, r RandomSource) (T, error) { return ChiSquared(a[0], r) }},
		{"student_t", 81, 1, 80, func(a []T, r RandomSource) (T, error) { return StudentT(a[0], r) }},
	} {
		report := replay(t.Errorf, tc.name, func(v string, a []T) (T, error) {
			return sampleAt(v, func(r RandomSource) (T, error) { return tc.draw(a, r) })
		})
		t.Logf("%s: %+v", tc.name, report)
		require(t, report.Rows == tc.rows && report.ErrorRows == tc.errors && report.XRows == tc.x, report)
		total += report.Rows
	}
	require(t, total == 311, total)
	total = 0
	for _, name := range []string{"dirichlet", "fisher_f"} {
		total += replayData(t, "dirichlet", name, func(v, a string) (T, error) {
			args := floatList[T](a)
			if name == "fisher_f" {
				return sampleAt(v, func(r RandomSource) (T, error) { return FisherF(args[0], args[1], r) })
			}
			r, _ := seeded(v)
			out := make([]T, len(args))
			if err := Dirichlet(args, out, r); err != nil {
				return 0, err
			}
			return out[indexNumber(strings.Split(v, "/j")[1])], nil
		})
	}
	require(t, total == choose(is32[T](), 134, 136), total)
}

func TestGammaBetaChiSquaredStudentTDirichletFisherFReplay(t *testing.T) {
	replayGamma[float64](t)
	replayGamma[float32](t)
}

func gammaProperties[T Float](t *testing.T) {
	a, b := &splitMix64{42}, &splitMix64{42}
	for range 16 {
		for _, draw := range gammaDraws[T]() {
			x, y := must(draw(a)), must(draw(b))
			require(t, math.Float64bits(float64(x)) == math.Float64bits(float64(y)), x, y)
		}
	}
	draws := append([]func(RandomSource) (T, error){func(r RandomSource) (T, error) { return Gamma(T(0.3), T(2), r) }}, gammaDraws[T]()...)
	for i, draw := range draws {
		r, sum := &splitMix64{uint64(i) + 1}, 0.0
		for range 20000 {
			y := float64(must(draw(r)))
			require(t, i == 4 || y >= 0, y)
			require(t, i != 2 || y <= 1, y)
			sum += y
		}
		expect := []float64{float64(T(0.3)) * 2, 5, 2.0 / 7, 3, 0}[i]
		variance := []float64{float64(T(0.3)) * 4, 5, 10.0 / (49 * 8), 6, 5.0 / 3}[i]
		require(t, math.Abs(sum/20000-expect) <= 4*math.Sqrt(variance/20000), i, sum/20000, expect)
	}
}

func gammaErrors[T Float](t *testing.T) {
	r := &constantSource{}
	for _, bad := range []T{0, -1, fromF64[T](math.NaN()), fromF64[T](math.Inf(1)), fromF64[T](math.Inf(-1))} {
		for _, tc := range []struct {
			name string
			draw func() (T, error)
		}{
			{"shape", func() (T, error) { return Gamma(bad, bad, r) }},
			{"scale", func() (T, error) { return Gamma(T(1), bad, r) }},
			{"a", func() (T, error) { return Beta(bad, bad, r) }},
			{"b", func() (T, error) { return Beta(T(1), bad, r) }},
			{"degrees_of_freedom", func() (T, error) { return ChiSquared(bad, r) }},
			{"degrees_of_freedom", func() (T, error) { return StudentT(bad, r) }},
			{"d1", func() (T, error) { return FisherF(bad, bad, r) }},
			{"d2", func() (T, error) { return FisherF(T(1), bad, r) }},
		} {
			_, err := tc.draw()
			require(t, errorMatches("InvalidInput:"+tc.name, err) && r.calls == 0, tc.name, err, r)
		}
		out := make([]T, 2)
		require(t, errorMatches("InvalidInput:alpha", Dirichlet([]T{1, bad}, out, r)) && r.calls == 0, r)
	}
	for _, tc := range []struct {
		alpha, out []T
		name       string
	}{
		{nil, nil, "alpha"},
		{[]T{1, fromF64[T](math.NaN())}, nil, "alpha"},
		{[]T{1, 1}, make([]T, 1), "out"},
		{[]T{1, 1}, make([]T, 3), "out"},
	} {
		require(t, errorMatches("InvalidInput:"+tc.name, Dirichlet(tc.alpha, tc.out, r)) && r.calls == 0, tc, r)
	}
	_, err := FisherF(fromF64[T](1e-20), fromF64[T](1e-20), &splitMix64{1})
	require(t, errorMatches("NoValue", err), err)
}

func dirichletProperties[T Float](t *testing.T) {
	a, b := &splitMix64{7}, &splitMix64{7}
	alpha := []T{2, 5, 1, 10}
	sums := make([]float64, 4)
	for range 10000 {
		x, y := make([]T, 4), make([]T, 4)
		require(t, Dirichlet(alpha, x, a) == nil && Dirichlet(alpha, y, b) == nil, x, y)
		total := T(0)
		for i, v := range x {
			require(t, math.Float64bits(float64(v)) == math.Float64bits(float64(y[i])) && v >= 0 && v <= 1, x, y)
			total += v
			sums[i] += float64(v)
		}
		require(t, abs(total-T(1)) <= T(32)*epsilon[T](), total)
	}
	for i, v := range alpha {
		af := float64(v)
		require(t, math.Abs(sums[i]/10000-af/18) <= 4*math.Sqrt(af*(18-af)/(18*18*19*10000)), sums)
	}
	sum := 0.0
	for range 10000 {
		x, y := must(FisherF(T(5), T(10), a)), must(FisherF(T(5), T(10), b))
		require(t, math.Float64bits(float64(x)) == math.Float64bits(float64(y)), x, y)
		sum += float64(x)
	}
	require(t, math.Abs(sum/10000-10.0/8) <= 4*math.Sqrt((200.0*13/(5*64*6))/10000), sum)
}

func TestGammaDirichletRoutePF64(t *testing.T) {
	gammaProperties[float64](t)
	gammaErrors[float64](t)
	dirichletProperties[float64](t)
}

func TestGammaDirichletRoutePF32(t *testing.T) {
	gammaProperties[float32](t)
	gammaErrors[float32](t)
	dirichletProperties[float32](t)
}
