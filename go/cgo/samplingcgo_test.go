//go:build cgo && ricemath_capi

package samplingcgo

import (
	"errors"
	"math"
	"os"
	"reflect"
	"strconv"
	"strings"
	"sync"
	"testing"

	sampling "ricemath.com/sampling"
	"ricemath.com/sampling/internal/fixture"
)

// The replay source is copied from the pure Go fixture helper, not production code.
type source struct{ state uint64 }

func (r *source) NextU64() uint64 {
	r.state += 0x9e3779b97f4a7c15
	z := r.state
	z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9
	z = (z ^ (z >> 27)) * 0x94d049bb133111eb
	return z ^ (z >> 31)
}

func must[T any](v T, err error) T {
	if err != nil {
		panic(err)
	}
	return v
}
func number(s string) float64 { return must(strconv.ParseFloat(s, 64)) }
func seeded(v string) (src *source, start int) {
	r, index := &source{}, 0
	for _, p := range strings.Split(v, "/") {
		if len(p) < 2 {
			continue
		}
		if _, err := strconv.ParseUint(p[1:], 10, 64); err != nil {
			continue
		}
		switch p[0] {
		case 's':
			r.state = must(strconv.ParseUint(p[1:], 10, 64))
		case 'i':
			index = must(strconv.Atoi(p[1:]))
		}
	}
	return r, index
}

func kind(err error) string {
	if err == nil {
		return "-"
	}
	var invalid *sampling.InvalidInputError
	if errors.As(err, &invalid) {
		return "InvalidInput:" + invalid.Name
	}
	if errors.Is(err, sampling.ErrNoValue) {
		return "NoValue"
	}
	if errors.Is(err, sampling.ErrNoConvergence) {
		return "NoConvergence"
	}
	return err.Error()
}

// Reflection shares the replay driver across the four public signatures.
func calls(f32, native bool) map[string]draw {
	table := map[string][4]any{
		"standard_normal": {StandardNormal, sampling.StandardNormal[float64], StandardNormalF32, sampling.StandardNormal[float32]},
		"normal":          {Normal, sampling.Normal[float64], NormalF32, sampling.Normal[float32]},
		"normal_tail":     {NormalTail, sampling.NormalTail[float64], NormalTailF32, sampling.NormalTail[float32]},
		"exponential":     {Exponential, sampling.Exponential[float64], ExponentialF32, sampling.Exponential[float32]},
		"weibull":         {Weibull, sampling.Weibull[float64], WeibullF32, sampling.Weibull[float32]},
		"gumbel":          {Gumbel, sampling.Gumbel[float64], GumbelF32, sampling.Gumbel[float32]},
		"logistic":        {Logistic, sampling.Logistic[float64], LogisticF32, sampling.Logistic[float32]},
		"cauchy":          {Cauchy, sampling.Cauchy[float64], CauchyF32, sampling.Cauchy[float32]},
		"pareto":          {Pareto, sampling.Pareto[float64], ParetoF32, sampling.Pareto[float32]},
		"gamma":           {Gamma, sampling.Gamma[float64], GammaF32, sampling.Gamma[float32]},
		"beta":            {Beta, sampling.Beta[float64], BetaF32, sampling.Beta[float32]},
		"chi_squared":     {ChiSquared, sampling.ChiSquared[float64], ChiSquaredF32, sampling.ChiSquared[float32]},
		"student_t":       {StudentT, sampling.StudentT[float64], StudentTF32, sampling.StudentT[float32]},
		"uniform_fine":    {UniformFine, sampling.UniformFine[float64], UniformFineF32, sampling.UniformFine[float32]},
		"uniform_open":    {UniformOpen, sampling.UniformOpen[float64], UniformOpenF32, sampling.UniformOpen[float32]},
		"stratified":      {Stratified, sampling.Stratified[float64], StratifiedF32, sampling.Stratified[float32]},
		"latin_hypercube": {LatinHypercube, sampling.LatinHypercube[float64], LatinHypercubeF32, sampling.LatinHypercube[float32]},
	}
	index := 0
	if f32 {
		index += 2
	}
	if !native {
		index++
	}
	result := make(map[string]draw, len(table))
	for name, functions := range table {
		result[name] = adapt(functions[index], name)
	}
	return result
}

type draw func([]float64, sampling.RandomSource) (float64, error)

func adapt(function any, name string) draw {
	return func(a []float64, r sampling.RandomSource) (float64, error) {
		f := reflect.ValueOf(function)
		ft := f.Type()
		args := make([]reflect.Value, 0, ft.NumIn())
		var buffer reflect.Value
		for i := range ft.NumIn() {
			typ := ft.In(i)
			switch {
			case typ.Kind() == reflect.Interface:
				args = append(args, reflect.ValueOf(r))
			case typ.Kind() == reflect.Slice:
				n := int(a[0])
				if name == "latin_hypercube" && typ.Elem().Kind() != reflect.Uint32 {
					n *= int(a[1])
				}
				v := reflect.MakeSlice(typ, n, n)
				args = append(args, v)
				if typ.Elem().Kind() != reflect.Uint32 {
					buffer = v
				}
			default:
				args = append(args, reflect.ValueOf(a[i]).Convert(typ))
			}
		}
		values := f.Call(args)
		last := values[len(values)-1]
		if last.Type().Implements(reflect.TypeFor[error]()) && !last.IsNil() {
			if err, ok := last.Interface().(error); ok {
				return 0, err
			}
		}
		if buffer.IsValid() {
			return buffer.Index(int(a[len(a)-1])).Float(), nil
		}
		return values[0].Convert(reflect.TypeFor[float64]()).Float(), nil
	}
}

func evaluate(row []string, a []float64, f, gf draw, f32 bool) (y, z float64, e, g error) {
	r, index := seeded(row[1])
	q, _ := seeded(row[1])
	switch row[0] {
	case "uniform_open":
		r.state = 0
		q.state = 0
		bits := must(strconv.ParseUint(row[1][1:], 10, 64))
		if f32 {
			y, z = float64(UniformOpenF32(bits)), float64(sampling.UniformOpen[float32](bits))
		} else {
			y, z = UniformOpen(bits), sampling.UniformOpen[float64](bits)
		}
	case "stratified", "latin_hypercube":
		a = append(a, float64(index))
		y, e = f(a, r)
		z, g = gf(a, q)
	default:
		for range index + 1 {
			y, e = f(a, r)
			z, g = gf(a, q)
			if e != nil || g != nil {
				break
			}
		}
	}
	return y, z, e, g
}

// Given every floating fixture row, when both implementations replay it, then O and agreement bounds hold.
func TestAgreement(t *testing.T) {
	for _, f32 := range []bool{false, true} {
		file, eps := "values.tsv", 0x1p-52
		if f32 {
			file, eps = "values_f32.tsv", 0x1p-23
		}
		table := must(fixture.Read("../testdata/fixtures/" + file))
		native, pure := calls(f32, true), calls(f32, false)
		rows, equal := 0, 0
		for _, row := range table.Rows {
			f, ok := native[row[0]]
			if !ok {
				continue
			}
			rows++
			a := must(fixture.Floats(row[2], ","))
			y, z, e, g := evaluate(row, a, f, pure[row[0]], f32)
			if kind(e) != row[3] || kind(g) != row[3] {
				t.Errorf("%s %v: errors %v / %v", file, row, e, g)
				continue
			}
			if e != nil {
				continue
			}
			o, bound := number(row[4]), number(row[7])*eps*number(row[6])
			if math.IsNaN(y) || math.IsNaN(z) || math.Abs(y-o) > bound || math.Abs(z-o) > bound || math.Abs(y-z) > 2*bound {
				t.Errorf("%s %v: cgo %.17g Go %.17g bound %g", file, row, y, z, bound)
			}
			if math.Float64bits(y) == math.Float64bits(z) {
				equal++
			}
		}
		if rows == 0 {
			t.Fatal("no fixture rows")
		}
		t.Logf("%s: %d rows, %d value rows equal bits", file, rows, equal)
	}
}

// Given eight independent calls, when run concurrently, then values and error fields stay local.
func TestConcurrent(t *testing.T) {
	var wg sync.WaitGroup
	for i := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for range 16 {
				y, e := Normal(float64(i), 0, &source{})
				if e != nil || math.Float64bits(y) != math.Float64bits(float64(i)) {
					t.Errorf("normal %d: %v %v", i, y, e)
				}
				_, e = Exponential(-float64(i+1), &source{})
				_, g := sampling.Exponential(-float64(i+1), &source{})
				var a, b *sampling.InvalidInputError
				if !errors.As(e, &a) || !errors.As(g, &b) || a.Name != b.Name || a.Reason != b.Reason {
					t.Errorf("error %v / %v", e, g)
				}
			}
		}()
	}
	wg.Wait()
}

type panicSource struct{}

func (panicSource) NextU64() uint64 { panic("source panic") }

// Given a panicking callback, when C returns, then the original panic resumes in Go.
func TestCallbackPanic(t *testing.T) {
	defer func() {
		if recover() != "source panic" {
			t.Error("lost source panic")
		}
	}()
	if _, err := StandardNormal(panicSource{}); err != nil {
		t.Errorf("StandardNormal: %v", err)
	}
}

func benchmark(b *testing.B, cgo, stratified bool) {
	name := "uniform_open"
	if stratified {
		name = "stratified"
	}
	var row []string
	for _, r := range must(fixture.Read("../testdata/fixtures/values.tsv")).Rows {
		if r[0] == name && r[3] == "-" {
			row = r
			break
		}
	}
	if row == nil {
		b.Fatal("no benchmark row")
	}
	r, _ := seeded(row[1])
	bits := uint64(0)
	out := []float64(nil)
	if stratified {
		out = make([]float64, int(number(row[2])))
	} else {
		bits = must(strconv.ParseUint(row[1][1:], 10, 64))
	}
	b.ResetTimer()
	for range b.N {
		switch {
		case stratified:
			var e error
			if cgo {
				e = Stratified(out, r)
			} else {
				e = sampling.Stratified(out, r)
			}
			if e != nil {
				b.Fatal(e)
			}
		case cgo:
			benchValue = UniformOpen(bits)
		default:
			benchValue = sampling.UniformOpen[float64](bits)
		}
	}
}

var benchValue float64

func BenchmarkUniformOpenGo(b *testing.B)  { benchmark(b, false, false) }
func BenchmarkUniformOpenCgo(b *testing.B) { benchmark(b, true, false) }
func BenchmarkStratifiedGo(b *testing.B)   { benchmark(b, false, true) }
func BenchmarkStratifiedCgo(b *testing.B)  { benchmark(b, true, true) }

// Given the integer and mutable-buffer signatures, when called, then Go and C agree on outputs and error kinds.
func TestBufferAndIntegerAgreement(t *testing.T) {
	for _, tc := range []struct {
		native, pure any
		args         []any
	}{
		{Bernoulli, sampling.Bernoulli[float64], []any{0.5}},
		{BernoulliF32, sampling.Bernoulli[float32], []any{float32(0.5)}},
		{Geometric, sampling.Geometric[float64], []any{0.5}},
		{GeometricF32, sampling.Geometric[float32], []any{float32(0.5)}},
		{BernoulliRatio, sampling.BernoulliRatio, []any{uint64(1), uint64(3)}},
		{UniformBelow, sampling.UniformBelow, []any{uint64(17)}},
		{UniformBelow, sampling.UniformBelow, []any{uint64(0)}},
		{Shuffle, sampling.Shuffle[uint64], []any{[]uint64{0, 1, 2, 3}}},
		{ChooseSorted, sampling.ChooseSorted, []any{uint64(12), make([]uint64, 3)}},
		{ReservoirOffer, sampling.ReservoirOffer, []any{make([]uint64, 2), new(uint64), uint64(7)}},
		{ReservoirOffer, sampling.ReservoirOffer, []any{[]uint64{}, new(uint64), uint64(7)}},
		{WeightedReservoirOffer, sampling.WeightedReservoirOffer[float64], []any{make([]uint64, 2), make([]float64, 2), new(int), uint64(7), 1.0}},
		{WeightedReservoirOfferF32, sampling.WeightedReservoirOffer[float32], []any{make([]uint64, 2), make([]float32, 2), new(int), uint64(7), float32(1)}},
		{WeightedReservoirOffer, sampling.WeightedReservoirOffer[float64], []any{make([]uint64, 2), make([]float64, 1), new(int), uint64(7), 1.0}},
		{WeightedReservoirOfferF32, sampling.WeightedReservoirOffer[float32], []any{make([]uint64, 2), make([]float32, 1), new(int), uint64(7), float32(1)}},
		{WeightedReservoirOffer, sampling.WeightedReservoirOffer[float64], []any{make([]uint64, 2), make([]float64, 2), new(int), uint64(7), -1.0}},
		{WeightedReservoirOfferF32, sampling.WeightedReservoirOffer[float32], []any{make([]uint64, 2), make([]float32, 2), new(int), uint64(7), float32(-1)}},
		{AliasBuild, sampling.AliasBuild, []any{[]uint64{1, 2}, make([]uint64, 2), make([]uint32, 2), make([]uint32, 2)}},
		{AliasSample, sampling.AliasSample, []any{[]uint64{3, 3}, []uint32{0, 1}, uint64(3)}},
	} {
		run := func(f any) ([]any, []any) {
			values := make([]reflect.Value, 0, len(tc.args)+1)
			for _, a := range tc.args {
				v := reflect.ValueOf(a)
				switch {
				case v.Kind() == reflect.Slice:
					w := reflect.MakeSlice(v.Type(), v.Len(), v.Len())
					reflect.Copy(w, v)
					v = w
				case v.Kind() == reflect.Pointer:
					w := reflect.New(v.Type().Elem())
					w.Elem().Set(v.Elem())
					v = w
				}
				values = append(values, v)
			}
			fn := reflect.ValueOf(f)
			if fn.Type().NumIn() > len(values) {
				values = append(values, reflect.ValueOf(&source{}))
			}
			outputs := fn.Call(values)
			result := make([]any, len(outputs))
			for i, v := range outputs {
				if v.Type().Implements(reflect.TypeFor[error]()) {
					if v.IsNil() {
						result[i] = "-"
					} else {
						if err, ok := v.Interface().(error); ok {
							result[i] = kind(err)
						}
					}
				} else {
					result[i] = v.Interface()
				}
			}
			buffers := make([]any, len(tc.args))
			for i := range tc.args {
				buffers[i] = values[i].Interface()
			}
			return result, buffers
		}
		a, b := run(tc.native)
		c, d := run(tc.pure)
		if !reflect.DeepEqual(a, c) || !reflect.DeepEqual(b, d) {
			t.Errorf("%T: %v %v / %v %v", tc.native, a, b, c, d)
		}
	}
}

// TestD510CgoFreshWordsEqualRust runs the fresh uniform_below points of
// tests/sverif/generated/fresh_points.tsv through the cgo UniformBelow; the Rust test
// fresh_exact_points checks Rust against the same rows, so equal values mean equal bits.
func TestD510CgoFreshWordsEqualRust(t *testing.T) {
	text, err := os.ReadFile("../../tests/sverif/generated/fresh_points.tsv")
	if err != nil {
		t.Skipf("fresh_points.tsv is absent (%v): not a full repository checkout", err)
	}
	count := 0
	for _, line := range strings.Split(string(text), "\n") {
		f := strings.Split(line, "\t")
		if len(f) < 6 || f[0] != "uniform_below" {
			continue
		}
		seed := must(strconv.ParseUint(f[2], 10, 64))
		n := must(strconv.ParseUint(f[3], 10, 64))
		want := must(strconv.ParseUint(f[5], 10, 64))
		got := must(UniformBelow(n, &source{seed}))
		if got != want {
			t.Errorf("uniform_below seed %d n %d: %d, want %d", seed, n, got, want)
		}
		count++
	}
	if count == 0 {
		t.Error("no fresh uniform_below rows")
	}
}
