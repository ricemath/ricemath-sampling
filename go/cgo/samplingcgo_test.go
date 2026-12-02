//go:build cgo

package samplingcgo

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"sync"
	"testing"

	sampling "github.com/ricemath/ricemath-sampling-rust/go"
	"github.com/ricemath/ricemath-sampling-rust/go/internal/fixture"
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
func seeded(v string) (*source, int) {
	r, index := &source{}, 0
	for _, p := range strings.Split(v, "/") {
		if len(p) < 2 {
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

type draw func([]float64, sampling.RandomSource) (float64, error)

func calls(f32, native bool) map[string]draw {
	if f32 {
		if native {
			return map[string]draw{
				"standard_normal": func(a []float64, r sampling.RandomSource) (float64, error) {
					y, e := StandardNormalF32(r)
					return float64(y), e
				},
				"normal": func(a []float64, r sampling.RandomSource) (float64, error) {
					y, e := NormalF32(float32(a[0]), float32(a[1]), r)
					return float64(y), e
				},
				"normal_tail": func(a []float64, r sampling.RandomSource) (float64, error) {
					y, e := NormalTailF32(float32(a[0]), r)
					return float64(y), e
				},
				"exponential": func(a []float64, r sampling.RandomSource) (float64, error) {
					y, e := ExponentialF32(float32(a[0]), r)
					return float64(y), e
				},
				"weibull": func(a []float64, r sampling.RandomSource) (float64, error) {
					y, e := WeibullF32(float32(a[0]), float32(a[1]), r)
					return float64(y), e
				},
				"gumbel": func(a []float64, r sampling.RandomSource) (float64, error) {
					y, e := GumbelF32(float32(a[0]), float32(a[1]), r)
					return float64(y), e
				},
				"logistic": func(a []float64, r sampling.RandomSource) (float64, error) {
					y, e := LogisticF32(float32(a[0]), float32(a[1]), r)
					return float64(y), e
				},
				"cauchy": func(a []float64, r sampling.RandomSource) (float64, error) {
					y, e := CauchyF32(float32(a[0]), float32(a[1]), r)
					return float64(y), e
				},
				"pareto": func(a []float64, r sampling.RandomSource) (float64, error) {
					y, e := ParetoF32(float32(a[0]), float32(a[1]), r)
					return float64(y), e
				},
				"gamma": func(a []float64, r sampling.RandomSource) (float64, error) {
					y, e := GammaF32(float32(a[0]), float32(a[1]), r)
					return float64(y), e
				},
				"beta": func(a []float64, r sampling.RandomSource) (float64, error) {
					y, e := BetaF32(float32(a[0]), float32(a[1]), r)
					return float64(y), e
				},
				"chi_squared": func(a []float64, r sampling.RandomSource) (float64, error) {
					y, e := ChiSquaredF32(float32(a[0]), r)
					return float64(y), e
				},
				"student_t": func(a []float64, r sampling.RandomSource) (float64, error) {
					y, e := StudentTF32(float32(a[0]), r)
					return float64(y), e
				},
				"uniform_fine": func(_ []float64, r sampling.RandomSource) (float64, error) { return float64(UniformFineF32(r)), nil },
				"uniform_open": func(_ []float64, r sampling.RandomSource) (float64, error) {
					return float64(UniformOpenF32(r.NextU64())), nil
				},
				"stratified": func(a []float64, r sampling.RandomSource) (float64, error) {
					n := int(a[0])
					if len(a) > 2 {
						n *= int(a[1])
					}
					out := make([]float32, n)
					e := StratifiedF32(out, r)
					if e != nil {
						return 0, e
					}
					return float64(out[int(a[len(a)-1])]), nil
				},
				"latin_hypercube": func(a []float64, r sampling.RandomSource) (float64, error) {
					n := int(a[0])
					if len(a) > 2 {
						n *= int(a[1])
					}
					out := make([]float32, n)
					e := LatinHypercubeF32(int(a[0]), out, make([]uint32, int(a[0])), r)
					if e != nil {
						return 0, e
					}
					return float64(out[int(a[len(a)-1])]), nil
				},
			}
		}
		return map[string]draw{
			"standard_normal": func(a []float64, r sampling.RandomSource) (float64, error) {
				y, e := sampling.StandardNormal[float32](r)
				return float64(y), e
			},
			"normal": func(a []float64, r sampling.RandomSource) (float64, error) {
				y, e := sampling.Normal[float32](float32(a[0]), float32(a[1]), r)
				return float64(y), e
			},
			"normal_tail": func(a []float64, r sampling.RandomSource) (float64, error) {
				y, e := sampling.NormalTail[float32](float32(a[0]), r)
				return float64(y), e
			},
			"exponential": func(a []float64, r sampling.RandomSource) (float64, error) {
				y, e := sampling.Exponential[float32](float32(a[0]), r)
				return float64(y), e
			},
			"weibull": func(a []float64, r sampling.RandomSource) (float64, error) {
				y, e := sampling.Weibull[float32](float32(a[0]), float32(a[1]), r)
				return float64(y), e
			},
			"gumbel": func(a []float64, r sampling.RandomSource) (float64, error) {
				y, e := sampling.Gumbel[float32](float32(a[0]), float32(a[1]), r)
				return float64(y), e
			},
			"logistic": func(a []float64, r sampling.RandomSource) (float64, error) {
				y, e := sampling.Logistic[float32](float32(a[0]), float32(a[1]), r)
				return float64(y), e
			},
			"cauchy": func(a []float64, r sampling.RandomSource) (float64, error) {
				y, e := sampling.Cauchy[float32](float32(a[0]), float32(a[1]), r)
				return float64(y), e
			},
			"pareto": func(a []float64, r sampling.RandomSource) (float64, error) {
				y, e := sampling.Pareto[float32](float32(a[0]), float32(a[1]), r)
				return float64(y), e
			},
			"gamma": func(a []float64, r sampling.RandomSource) (float64, error) {
				y, e := sampling.Gamma[float32](float32(a[0]), float32(a[1]), r)
				return float64(y), e
			},
			"beta": func(a []float64, r sampling.RandomSource) (float64, error) {
				y, e := sampling.Beta[float32](float32(a[0]), float32(a[1]), r)
				return float64(y), e
			},
			"chi_squared": func(a []float64, r sampling.RandomSource) (float64, error) {
				y, e := sampling.ChiSquared[float32](float32(a[0]), r)
				return float64(y), e
			},
			"student_t": func(a []float64, r sampling.RandomSource) (float64, error) {
				y, e := sampling.StudentT[float32](float32(a[0]), r)
				return float64(y), e
			},
			"uniform_fine": func(_ []float64, r sampling.RandomSource) (float64, error) {
				return float64(sampling.UniformFine[float32](r)), nil
			},
			"uniform_open": func(_ []float64, r sampling.RandomSource) (float64, error) {
				return float64(sampling.UniformOpen[float32](r.NextU64())), nil
			},
			"stratified": func(a []float64, r sampling.RandomSource) (float64, error) {
				n := int(a[0])
				if len(a) > 2 {
					n *= int(a[1])
				}
				out := make([]float32, n)
				e := sampling.Stratified[float32](out, r)
				if e != nil {
					return 0, e
				}
				return float64(out[int(a[len(a)-1])]), nil
			},
			"latin_hypercube": func(a []float64, r sampling.RandomSource) (float64, error) {
				n := int(a[0])
				if len(a) > 2 {
					n *= int(a[1])
				}
				out := make([]float32, n)
				e := sampling.LatinHypercube[float32](int(a[0]), out, make([]uint32, int(a[0])), r)
				if e != nil {
					return 0, e
				}
				return float64(out[int(a[len(a)-1])]), nil
			},
		}
		if native {
			return map[string]draw{
				"standard_normal": func(a []float64, r sampling.RandomSource) (float64, error) {
					y, e := StandardNormal(r)
					return float64(y), e
				},
				"normal": func(a []float64, r sampling.RandomSource) (float64, error) {
					y, e := Normal(a[0], a[1], r)
					return float64(y), e
				},
				"normal_tail": func(a []float64, r sampling.RandomSource) (float64, error) {
					y, e := NormalTail(a[0], r)
					return float64(y), e
				},
				"exponential": func(a []float64, r sampling.RandomSource) (float64, error) {
					y, e := Exponential(a[0], r)
					return float64(y), e
				},
				"weibull": func(a []float64, r sampling.RandomSource) (float64, error) {
					y, e := Weibull(a[0], a[1], r)
					return float64(y), e
				},
				"gumbel": func(a []float64, r sampling.RandomSource) (float64, error) {
					y, e := Gumbel(a[0], a[1], r)
					return float64(y), e
				},
				"logistic": func(a []float64, r sampling.RandomSource) (float64, error) {
					y, e := Logistic(a[0], a[1], r)
					return float64(y), e
				},
				"cauchy": func(a []float64, r sampling.RandomSource) (float64, error) {
					y, e := Cauchy(a[0], a[1], r)
					return float64(y), e
				},
				"pareto": func(a []float64, r sampling.RandomSource) (float64, error) {
					y, e := Pareto(a[0], a[1], r)
					return float64(y), e
				},
				"gamma": func(a []float64, r sampling.RandomSource) (float64, error) {
					y, e := Gamma(a[0], a[1], r)
					return float64(y), e
				},
				"beta": func(a []float64, r sampling.RandomSource) (float64, error) {
					y, e := Beta(a[0], a[1], r)
					return float64(y), e
				},
				"chi_squared": func(a []float64, r sampling.RandomSource) (float64, error) {
					y, e := ChiSquared(a[0], r)
					return float64(y), e
				},
				"student_t": func(a []float64, r sampling.RandomSource) (float64, error) {
					y, e := StudentT(a[0], r)
					return float64(y), e
				},
				"uniform_fine": func(_ []float64, r sampling.RandomSource) (float64, error) { return float64(UniformFine(r)), nil },
				"uniform_open": func(_ []float64, r sampling.RandomSource) (float64, error) {
					return float64(UniformOpen(r.NextU64())), nil
				},
				"stratified": func(a []float64, r sampling.RandomSource) (float64, error) {
					n := int(a[0])
					if len(a) > 2 {
						n *= int(a[1])
					}
					out := make([]float64, n)
					e := Stratified(out, r)
					if e != nil {
						return 0, e
					}
					return float64(out[int(a[len(a)-1])]), nil
				},
				"latin_hypercube": func(a []float64, r sampling.RandomSource) (float64, error) {
					n := int(a[0])
					if len(a) > 2 {
						n *= int(a[1])
					}
					out := make([]float64, n)
					e := LatinHypercube(int(a[0]), out, make([]uint32, int(a[0])), r)
					if e != nil {
						return 0, e
					}
					return float64(out[int(a[len(a)-1])]), nil
				},
			}
		}
		return map[string]draw{
			"standard_normal": func(a []float64, r sampling.RandomSource) (float64, error) {
				y, e := sampling.StandardNormal[float64](r)
				return float64(y), e
			},
			"normal": func(a []float64, r sampling.RandomSource) (float64, error) {
				y, e := sampling.Normal[float64](a[0], a[1], r)
				return float64(y), e
			},
			"normal_tail": func(a []float64, r sampling.RandomSource) (float64, error) {
				y, e := sampling.NormalTail[float64](a[0], r)
				return float64(y), e
			},
			"exponential": func(a []float64, r sampling.RandomSource) (float64, error) {
				y, e := sampling.Exponential[float64](a[0], r)
				return float64(y), e
			},
			"weibull": func(a []float64, r sampling.RandomSource) (float64, error) {
				y, e := sampling.Weibull[float64](a[0], a[1], r)
				return float64(y), e
			},
			"gumbel": func(a []float64, r sampling.RandomSource) (float64, error) {
				y, e := sampling.Gumbel[float64](a[0], a[1], r)
				return float64(y), e
			},
			"logistic": func(a []float64, r sampling.RandomSource) (float64, error) {
				y, e := sampling.Logistic[float64](a[0], a[1], r)
				return float64(y), e
			},
			"cauchy": func(a []float64, r sampling.RandomSource) (float64, error) {
				y, e := sampling.Cauchy[float64](a[0], a[1], r)
				return float64(y), e
			},
			"pareto": func(a []float64, r sampling.RandomSource) (float64, error) {
				y, e := sampling.Pareto[float64](a[0], a[1], r)
				return float64(y), e
			},
			"gamma": func(a []float64, r sampling.RandomSource) (float64, error) {
				y, e := sampling.Gamma[float64](a[0], a[1], r)
				return float64(y), e
			},
			"beta": func(a []float64, r sampling.RandomSource) (float64, error) {
				y, e := sampling.Beta[float64](a[0], a[1], r)
				return float64(y), e
			},
			"chi_squared": func(a []float64, r sampling.RandomSource) (float64, error) {
				y, e := sampling.ChiSquared[float64](a[0], r)
				return float64(y), e
			},
			"student_t": func(a []float64, r sampling.RandomSource) (float64, error) {
				y, e := sampling.StudentT[float64](a[0], r)
				return float64(y), e
			},
			"uniform_fine": func(_ []float64, r sampling.RandomSource) (float64, error) {
				return float64(sampling.UniformFine[float64](r)), nil
			},
			"uniform_open": func(_ []float64, r sampling.RandomSource) (float64, error) {
				return float64(sampling.UniformOpen[float64](r.NextU64())), nil
			},
			"stratified": func(a []float64, r sampling.RandomSource) (float64, error) {
				n := int(a[0])
				if len(a) > 2 {
					n *= int(a[1])
				}
				out := make([]float64, n)
				e := sampling.Stratified[float64](out, r)
				if e != nil {
					return 0, e
				}
				return float64(out[int(a[len(a)-1])]), nil
			},
			"latin_hypercube": func(a []float64, r sampling.RandomSource) (float64, error) {
				n := int(a[0])
				if len(a) > 2 {
					n *= int(a[1])
				}
				out := make([]float64, n)
				e := sampling.LatinHypercube[float64](int(a[0]), out, make([]uint32, int(a[0])), r)
				if e != nil {
					return 0, e
				}
				return float64(out[int(a[len(a)-1])]), nil
			},
		}
	}
}

// Given every floating fixture row, when both implementations replay it, then O and agreement bounds hold.
func TestAgreement(t *testing.T) {
	for _, f32 := range []bool{false, true} {
		file, eps := "values.tsv", 0x1p-52
		if f32 {
			file, eps = "values_f32.tsv", 0x1p-23
		}
		table := must(fixture.Read("../../tests/fixtures/" + file))
		native, pure := calls(f32, true), calls(f32, false)
		rows, equal := 0, 0
		for _, row := range table.Rows {
			f, ok := native[row[0]]
			if !ok {
				continue
			}
			rows++
			a := []float64{}
			if row[2] != "-" {
				for _, p := range strings.Split(row[2], ",") {
					a = append(a, number(p))
				}
			}
			r, index := seeded(row[1])
			q, _ := seeded(row[1])
			var y, z float64
			var e, g error
			if row[0] == "uniform_open" {
				r.state = 0
				q.state = 0
				bits := must(strconv.ParseUint(row[1][1:], 10, 64))
				if f32 {
					y, z = float64(UniformOpenF32(bits)), float64(sampling.UniformOpen[float32](bits))
				} else {
					y, z = UniformOpen(bits), sampling.UniformOpen[float64](bits)
				}
			} else if row[0] == "stratified" || row[0] == "latin_hypercube" {
				a = append(a, float64(index))
				y, e = f(a, r)
				z, g = pure[row[0]](a, q)
			} else {
				for range index + 1 {
					y, e = f(a, r)
					z, g = pure[row[0]](a, q)
					if e != nil || g != nil {
						break
					}
				}
			}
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
	_, _ = StandardNormal(panicSource{})
}

func benchmark(b *testing.B, cgo, stratified bool) {
	name := "uniform_open"
	if stratified {
		name = "stratified"
	}
	var row []string
	for _, r := range must(fixture.Read("../../tests/fixtures/values.tsv")).Rows {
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
		if stratified {
			var e error
			if cgo {
				e = Stratified(out, r)
			} else {
				e = sampling.Stratified(out, r)
			}
			if e != nil {
				b.Fatal(e)
			}
		} else if cgo {
			benchValue = UniformOpen(bits)
		} else {
			benchValue = sampling.UniformOpen[float64](bits)
		}
	}
}

var benchValue float64

func BenchmarkUniformOpenGo(b *testing.B)  { benchmark(b, false, false) }
func BenchmarkUniformOpenCgo(b *testing.B) { benchmark(b, true, false) }
func BenchmarkStratifiedGo(b *testing.B)   { benchmark(b, false, true) }
func BenchmarkStratifiedCgo(b *testing.B)  { benchmark(b, true, true) }
