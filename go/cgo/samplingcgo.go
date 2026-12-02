//go:build cgo

package samplingcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_sampling_capi.a -ldl -lpthread -lm
#include "ricemath_sampling.h"
extern uint64_t rmGoNext(uintptr_t handle);
uint64_t bridge(void *ctx) { return rmGoNext((uintptr_t)ctx); }
static void *context(uintptr_t handle) { return (void *)handle; }
static int32_t sample(int op, double a, double b, uint64_t bits, rm_sampling_next_u64 next, void *ctx, double *out, rm_sampling_error_detail *d) {
 switch(op) {
 case 0: return rm_sampling_standard_normal(next,ctx,out,d);
 case 1: return rm_sampling_normal(a,b,next,ctx,out,d);
 case 2: return rm_sampling_normal_tail(a,next,ctx,out,d);
 case 3: return rm_sampling_exponential(a,next,ctx,out,d);
 case 4: return rm_sampling_weibull(a,b,next,ctx,out,d);
 case 5: return rm_sampling_gumbel(a,b,next,ctx,out,d);
 case 6: return rm_sampling_logistic(a,b,next,ctx,out,d);
 case 7: return rm_sampling_cauchy(a,b,next,ctx,out,d);
 case 8: return rm_sampling_pareto(a,b,next,ctx,out,d);
 case 9: return rm_sampling_gamma(a,b,next,ctx,out,d);
 case 10: return rm_sampling_beta(a,b,next,ctx,out,d);
 case 11: return rm_sampling_chi_squared(a,next,ctx,out,d);
 case 12: return rm_sampling_student_t(a,next,ctx,out,d);
 case 13: return rm_sampling_uniform_fine(next,ctx,out,d);
 case 14: return rm_sampling_uniform_open(bits,out,d);
 default: return RM_SAMPLING_UNKNOWN_ERROR;
 }
}
static int32_t sample_f32(int op, float a, float b, uint64_t bits, rm_sampling_next_u64 next, void *ctx, float *out, rm_sampling_error_detail *d) {
 switch(op) {
 case 0: return rm_sampling_standard_normal_f32(next,ctx,out,d);
 case 1: return rm_sampling_normal_f32(a,b,next,ctx,out,d);
 case 2: return rm_sampling_normal_tail_f32(a,next,ctx,out,d);
 case 3: return rm_sampling_exponential_f32(a,next,ctx,out,d);
 case 4: return rm_sampling_weibull_f32(a,b,next,ctx,out,d);
 case 5: return rm_sampling_gumbel_f32(a,b,next,ctx,out,d);
 case 6: return rm_sampling_logistic_f32(a,b,next,ctx,out,d);
 case 7: return rm_sampling_cauchy_f32(a,b,next,ctx,out,d);
 case 8: return rm_sampling_pareto_f32(a,b,next,ctx,out,d);
 case 9: return rm_sampling_gamma_f32(a,b,next,ctx,out,d);
 case 10: return rm_sampling_beta_f32(a,b,next,ctx,out,d);
 case 11: return rm_sampling_chi_squared_f32(a,next,ctx,out,d);
 case 12: return rm_sampling_student_t_f32(a,next,ctx,out,d);
 case 13: return rm_sampling_uniform_fine_f32(next,ctx,out,d);
 case 14: return rm_sampling_uniform_open_f32(bits,out,d);
 default: return RM_SAMPLING_UNKNOWN_ERROR;
 }
}
*/
import "C"

import (
	"fmt"
	"runtime/cgo"
	"strings"
	"unsafe"

	sampling "github.com/ricemath/ricemath-sampling-rust/go"
)

type callState struct {
	rng    sampling.RandomSource
	failed bool
	value  any
}

func invoke(rng sampling.RandomSource, names string, f func(C.rm_sampling_next_u64, unsafe.Pointer, *C.rm_sampling_error_detail) C.int32_t) error {
	state := &callState{rng: rng}
	handle := cgo.NewHandle(state)
	defer handle.Delete()
	var detail C.rm_sampling_error_detail
	code := f(C.rm_sampling_next_u64(C.bridge), C.context(C.uintptr_t(handle)), &detail)
	if state.failed {
		panic(state.value)
	}
	return status(code, &detail, names)
}

func status(code C.int32_t, d *C.rm_sampling_error_detail, names string) error {
	if code == 0 {
		return nil
	}
	reason := C.GoString(&d.reason[0])
	switch C.rm_sampling_error_kind(code) {
	case C.RM_SAMPLING_INVALID_INPUT:
		name := C.GoString(&d.field[0])
		if name == "" {
			fields := strings.Split(names, ",")
			pos := int(code)/256 - 1
			if pos >= 0 && pos < len(fields) {
				name = fields[pos]
			}
		}
		return &sampling.InvalidInputError{Name: name, Reason: reason}
	case C.RM_SAMPLING_NO_VALUE:
		return &sampling.NoValueError{Reason: reason}
	case C.RM_SAMPLING_NO_CONVERGENCE:
		return &sampling.NoConvergenceError{Reason: reason}
	default:
		return fmt.Errorf("samplingcgo: status %s (%d)", C.GoString(C.rm_sampling_error_kind_name(code)), int32(code))
	}
}

// pointer supplies a non-null, aligned address even for an empty C slice.
// C borrows the memory synchronously and never retains the pointer.
func pointer[T any](s []T) unsafe.Pointer {
	if len(s) == 0 {
		return unsafe.Pointer(new(T))
	}
	return unsafe.Pointer(&s[0])
}

func scalar[T float32 | float64 | uint64](rng sampling.RandomSource, names string, f func(unsafe.Pointer, C.rm_sampling_next_u64, unsafe.Pointer, *C.rm_sampling_error_detail) C.int32_t) (T, error) {
	var out T
	err := invoke(rng, names, func(next C.rm_sampling_next_u64, ctx unsafe.Pointer, d *C.rm_sampling_error_detail) C.int32_t {
		return f(unsafe.Pointer(&out), next, ctx, d)
	})
	return out, err
}

func sample[T float32 | float64](op int, rng sampling.RandomSource, a, b T, bits uint64) (T, error) {
	return scalar[T](rng, "", func(out unsafe.Pointer, next C.rm_sampling_next_u64, ctx unsafe.Pointer, d *C.rm_sampling_error_detail) C.int32_t {
		if _, ok := any(a).(float32); ok {
			return C.sample_f32(C.int(op), C.float(a), C.float(b), C.uint64_t(bits), next, ctx, (*C.float)(out), d)
		}
		return C.sample(C.int(op), C.double(a), C.double(b), C.uint64_t(bits), next, ctx, (*C.double)(out), d)
	})
}

func certain[T float32 | float64](op int, rng sampling.RandomSource, a, b T, bits uint64) T {
	y, err := sample(op, rng, a, b, bits)
	if err != nil {
		panic(err)
	}
	return y
}

// StandardNormal calls the corresponding Rust sampler; see package sampling for its input contract.
func StandardNormal(rng sampling.RandomSource) (float64, error) {
	return sample[float64](0, rng, 0, 0, 0)
}

// StandardNormalF32 calls the corresponding Rust sampler; see package sampling for its input contract.
func StandardNormalF32(rng sampling.RandomSource) (float32, error) {
	return sample[float32](0, rng, 0, 0, 0)
}

// Normal calls the corresponding Rust sampler; see package sampling for its input contract.
func Normal(mean float64, standardDeviation float64, rng sampling.RandomSource) (float64, error) {
	return sample[float64](1, rng, mean, standardDeviation, 0)
}

// NormalF32 calls the corresponding Rust sampler; see package sampling for its input contract.
func NormalF32(mean float32, standardDeviation float32, rng sampling.RandomSource) (float32, error) {
	return sample[float32](1, rng, mean, standardDeviation, 0)
}

// NormalTail calls the corresponding Rust sampler; see package sampling for its input contract.
func NormalTail(a float64, rng sampling.RandomSource) (float64, error) {
	return sample[float64](2, rng, a, 0, 0)
}

// NormalTailF32 calls the corresponding Rust sampler; see package sampling for its input contract.
func NormalTailF32(a float32, rng sampling.RandomSource) (float32, error) {
	return sample[float32](2, rng, a, 0, 0)
}

// Exponential calls the corresponding Rust sampler; see package sampling for its input contract.
func Exponential(rate float64, rng sampling.RandomSource) (float64, error) {
	return sample[float64](3, rng, rate, 0, 0)
}

// ExponentialF32 calls the corresponding Rust sampler; see package sampling for its input contract.
func ExponentialF32(rate float32, rng sampling.RandomSource) (float32, error) {
	return sample[float32](3, rng, rate, 0, 0)
}

// Weibull calls the corresponding Rust sampler; see package sampling for its input contract.
func Weibull(shape float64, scale float64, rng sampling.RandomSource) (float64, error) {
	return sample[float64](4, rng, shape, scale, 0)
}

// WeibullF32 calls the corresponding Rust sampler; see package sampling for its input contract.
func WeibullF32(shape float32, scale float32, rng sampling.RandomSource) (float32, error) {
	return sample[float32](4, rng, shape, scale, 0)
}

// Gumbel calls the corresponding Rust sampler; see package sampling for its input contract.
func Gumbel(location float64, scale float64, rng sampling.RandomSource) (float64, error) {
	return sample[float64](5, rng, location, scale, 0)
}

// GumbelF32 calls the corresponding Rust sampler; see package sampling for its input contract.
func GumbelF32(location float32, scale float32, rng sampling.RandomSource) (float32, error) {
	return sample[float32](5, rng, location, scale, 0)
}

// Logistic calls the corresponding Rust sampler; see package sampling for its input contract.
func Logistic(location float64, scale float64, rng sampling.RandomSource) (float64, error) {
	return sample[float64](6, rng, location, scale, 0)
}

// LogisticF32 calls the corresponding Rust sampler; see package sampling for its input contract.
func LogisticF32(location float32, scale float32, rng sampling.RandomSource) (float32, error) {
	return sample[float32](6, rng, location, scale, 0)
}

// Cauchy calls the corresponding Rust sampler; see package sampling for its input contract.
func Cauchy(location float64, scale float64, rng sampling.RandomSource) (float64, error) {
	return sample[float64](7, rng, location, scale, 0)
}

// CauchyF32 calls the corresponding Rust sampler; see package sampling for its input contract.
func CauchyF32(location float32, scale float32, rng sampling.RandomSource) (float32, error) {
	return sample[float32](7, rng, location, scale, 0)
}

// Pareto calls the corresponding Rust sampler; see package sampling for its input contract.
func Pareto(shape float64, scale float64, rng sampling.RandomSource) (float64, error) {
	return sample[float64](8, rng, shape, scale, 0)
}

// ParetoF32 calls the corresponding Rust sampler; see package sampling for its input contract.
func ParetoF32(shape float32, scale float32, rng sampling.RandomSource) (float32, error) {
	return sample[float32](8, rng, shape, scale, 0)
}

// Gamma calls the corresponding Rust sampler; see package sampling for its input contract.
func Gamma(shape float64, scale float64, rng sampling.RandomSource) (float64, error) {
	return sample[float64](9, rng, shape, scale, 0)
}

// GammaF32 calls the corresponding Rust sampler; see package sampling for its input contract.
func GammaF32(shape float32, scale float32, rng sampling.RandomSource) (float32, error) {
	return sample[float32](9, rng, shape, scale, 0)
}

// Beta calls the corresponding Rust sampler; see package sampling for its input contract.
func Beta(a float64, b float64, rng sampling.RandomSource) (float64, error) {
	return sample[float64](10, rng, a, b, 0)
}

// BetaF32 calls the corresponding Rust sampler; see package sampling for its input contract.
func BetaF32(a float32, b float32, rng sampling.RandomSource) (float32, error) {
	return sample[float32](10, rng, a, b, 0)
}

// ChiSquared calls the corresponding Rust sampler; see package sampling for its input contract.
func ChiSquared(degreesOfFreedom float64, rng sampling.RandomSource) (float64, error) {
	return sample[float64](11, rng, degreesOfFreedom, 0, 0)
}

// ChiSquaredF32 calls the corresponding Rust sampler; see package sampling for its input contract.
func ChiSquaredF32(degreesOfFreedom float32, rng sampling.RandomSource) (float32, error) {
	return sample[float32](11, rng, degreesOfFreedom, 0, 0)
}

// StudentT calls the corresponding Rust sampler; see package sampling for its input contract.
func StudentT(degreesOfFreedom float64, rng sampling.RandomSource) (float64, error) {
	return sample[float64](12, rng, degreesOfFreedom, 0, 0)
}

// StudentTF32 calls the corresponding Rust sampler; see package sampling for its input contract.
func StudentTF32(degreesOfFreedom float32, rng sampling.RandomSource) (float32, error) {
	return sample[float32](12, rng, degreesOfFreedom, 0, 0)
}

// UniformFine calls the corresponding Rust sampler; see package sampling for its input contract.
func UniformFine(rng sampling.RandomSource) float64 {
	return certain[float64](13, rng, 0, 0, 0)
}

// UniformFineF32 calls the corresponding Rust sampler; see package sampling for its input contract.
func UniformFineF32(rng sampling.RandomSource) float32 {
	return certain[float32](13, rng, 0, 0, 0)
}

// UniformOpen calls the corresponding Rust sampler; see package sampling for its input contract.
func UniformOpen(bits uint64) float64 {
	return certain[float64](14, nil, 0, 0, bits)
}

// UniformOpenF32 calls the corresponding Rust sampler; see package sampling for its input contract.
func UniformOpenF32(bits uint64) float32 {
	return certain[float32](14, nil, 0, 0, bits)
}

// Bernoulli calls the corresponding Rust sampler; see package sampling for its input contract.
func Bernoulli(p float64, rng sampling.RandomSource) (bool, error) {
	var out C.int32_t
	err := invoke(rng, "p,next_u64,ctx,out,detail", func(next C.rm_sampling_next_u64, ctx unsafe.Pointer, d *C.rm_sampling_error_detail) C.int32_t {
		return C.rm_sampling_bernoulli(C.double(p), next, ctx, &out, d)
	})
	return out != 0, err
}

// Geometric calls the corresponding Rust sampler; see package sampling for its input contract.
func Geometric(p float64, rng sampling.RandomSource) (uint64, error) {
	return scalar[uint64](rng, "p,next_u64,ctx,out,detail", func(out unsafe.Pointer, next C.rm_sampling_next_u64, ctx unsafe.Pointer, d *C.rm_sampling_error_detail) C.int32_t {
		return C.rm_sampling_geometric(C.double(p), next, ctx, (*C.uint64_t)(out), d)
	})
}

// BernoulliF32 calls the corresponding Rust sampler; see package sampling for its input contract.
func BernoulliF32(p float32, rng sampling.RandomSource) (bool, error) {
	var out C.int32_t
	err := invoke(rng, "p,next_u64,ctx,out,detail", func(next C.rm_sampling_next_u64, ctx unsafe.Pointer, d *C.rm_sampling_error_detail) C.int32_t {
		return C.rm_sampling_bernoulli_f32(C.float(p), next, ctx, &out, d)
	})
	return out != 0, err
}

// GeometricF32 calls the corresponding Rust sampler; see package sampling for its input contract.
func GeometricF32(p float32, rng sampling.RandomSource) (uint64, error) {
	return scalar[uint64](rng, "p,next_u64,ctx,out,detail", func(out unsafe.Pointer, next C.rm_sampling_next_u64, ctx unsafe.Pointer, d *C.rm_sampling_error_detail) C.int32_t {
		return C.rm_sampling_geometric_f32(C.float(p), next, ctx, (*C.uint64_t)(out), d)
	})
}

// BernoulliRatio calls the corresponding Rust sampler; see package sampling for its input contract.
func BernoulliRatio(numerator uint64, denominator uint64, rng sampling.RandomSource) (bool, error) {
	var out C.int32_t
	err := invoke(rng, "numerator,denominator,next_u64,ctx,out,detail", func(next C.rm_sampling_next_u64, ctx unsafe.Pointer, d *C.rm_sampling_error_detail) C.int32_t {
		return C.rm_sampling_bernoulli_ratio(C.uint64_t(numerator), C.uint64_t(denominator), next, ctx, &out, d)
	})
	return out != 0, err
}

// UniformBelow calls the corresponding Rust sampler; see package sampling for its input contract.
func UniformBelow(n uint64, rng sampling.RandomSource) (uint64, error) {
	return scalar[uint64](rng, "n,next_u64,ctx,out,detail", func(out unsafe.Pointer, next C.rm_sampling_next_u64, ctx unsafe.Pointer, d *C.rm_sampling_error_detail) C.int32_t {
		return C.rm_sampling_uniform_below(C.uint64_t(n), next, ctx, (*C.uint64_t)(out), d)
	})
}

// Shuffle calls the corresponding Rust sampler; see package sampling for its input contract.
func Shuffle(items []uint64, rng sampling.RandomSource) error {
	return invoke(rng, "items,items_len,next_u64,ctx,detail", func(next C.rm_sampling_next_u64, ctx unsafe.Pointer, d *C.rm_sampling_error_detail) C.int32_t {
		return C.rm_sampling_shuffle_u64((*C.uint64_t)(pointer(items)), C.size_t(len(items)), next, ctx, d)
	})
}

// ChooseSorted calls the corresponding Rust sampler; see package sampling for its input contract.
func ChooseSorted(n uint64, out []uint64, rng sampling.RandomSource) error {
	return invoke(rng, "n,out,out_len,next_u64,ctx,detail", func(next C.rm_sampling_next_u64, ctx unsafe.Pointer, d *C.rm_sampling_error_detail) C.int32_t {
		return C.rm_sampling_choose_sorted(C.uint64_t(n), (*C.uint64_t)(pointer(out)), C.size_t(len(out)), next, ctx, d)
	})
}

// ReservoirOffer calls the corresponding Rust sampler; see package sampling for its input contract.
func ReservoirOffer(items []uint64, seen *uint64, item uint64, rng sampling.RandomSource) error {
	var seenValue C.uint64_t
	if seen != nil {
		seenValue = C.uint64_t(*seen)
	}
	var seenPointer *C.uint64_t
	if seen != nil {
		seenPointer = &seenValue
	}
	err := invoke(rng, "items,items_len,seen,item,next_u64,ctx,detail", func(next C.rm_sampling_next_u64, ctx unsafe.Pointer, d *C.rm_sampling_error_detail) C.int32_t {
		return C.rm_sampling_reservoir_offer((*C.uint64_t)(pointer(items)), C.size_t(len(items)), seenPointer, C.uint64_t(item), next, ctx, d)
	})
	if seen != nil {
		*seen = uint64(seenValue)
	}
	return err
}

// WeightedReservoirOffer calls the corresponding Rust sampler; see package sampling for its input contract.
func WeightedReservoirOffer(items []uint64, keys []float64, length *int, item uint64, weight float64, rng sampling.RandomSource) error {
	var lengthValue C.size_t
	if length != nil {
		lengthValue = C.size_t(*length)
	}
	var lengthPointer *C.size_t
	if length != nil {
		lengthPointer = &lengthValue
	}
	err := invoke(rng, "items,items_len,keys,keys_len,len,item,weight,next_u64,ctx,detail", func(next C.rm_sampling_next_u64, ctx unsafe.Pointer, d *C.rm_sampling_error_detail) C.int32_t {
		return C.rm_sampling_weighted_reservoir_offer((*C.uint64_t)(pointer(items)), C.size_t(len(items)), (*C.double)(pointer(keys)), C.size_t(len(keys)), lengthPointer, C.uint64_t(item), C.double(weight), next, ctx, d)
	})
	if length != nil {
		*length = int(lengthValue)
	}
	return err
}

// WeightedReservoirOfferF32 calls the corresponding Rust sampler; see package sampling for its input contract.
func WeightedReservoirOfferF32(items []uint64, keys []float32, length *int, item uint64, weight float32, rng sampling.RandomSource) error {
	var lengthValue C.size_t
	if length != nil {
		lengthValue = C.size_t(*length)
	}
	var lengthPointer *C.size_t
	if length != nil {
		lengthPointer = &lengthValue
	}
	err := invoke(rng, "items,items_len,keys,keys_len,len,item,weight,next_u64,ctx,detail", func(next C.rm_sampling_next_u64, ctx unsafe.Pointer, d *C.rm_sampling_error_detail) C.int32_t {
		return C.rm_sampling_weighted_reservoir_offer_f32((*C.uint64_t)(pointer(items)), C.size_t(len(items)), (*C.float)(pointer(keys)), C.size_t(len(keys)), lengthPointer, C.uint64_t(item), C.float(weight), next, ctx, d)
	})
	if length != nil {
		*length = int(lengthValue)
	}
	return err
}

// AliasBuild calls the corresponding Rust sampler; see package sampling for its input contract.
func AliasBuild(weights []uint64, threshold []uint64, alias []uint32, work []uint32) (uint64, error) {
	return scalar[uint64](nil, "weights,weights_len,threshold,threshold_len,alias,alias_len,work,work_len,out,detail", func(out unsafe.Pointer, _ C.rm_sampling_next_u64, _ unsafe.Pointer, d *C.rm_sampling_error_detail) C.int32_t {
		return C.rm_sampling_alias_build((*C.uint64_t)(pointer(weights)), C.size_t(len(weights)), (*C.uint64_t)(pointer(threshold)), C.size_t(len(threshold)), (*C.uint32_t)(pointer(alias)), C.size_t(len(alias)), (*C.uint32_t)(pointer(work)), C.size_t(len(work)), (*C.uint64_t)(out), d)
	})
}

// AliasSample calls the corresponding Rust sampler; see package sampling for its input contract.
func AliasSample(threshold []uint64, alias []uint32, total uint64, rng sampling.RandomSource) (int, error) {
	var out C.size_t
	err := invoke(rng, "threshold,threshold_len,alias,alias_len,total,next_u64,ctx,out,detail", func(next C.rm_sampling_next_u64, ctx unsafe.Pointer, d *C.rm_sampling_error_detail) C.int32_t {
		return C.rm_sampling_alias_sample((*C.uint64_t)(pointer(threshold)), C.size_t(len(threshold)), (*C.uint32_t)(pointer(alias)), C.size_t(len(alias)), C.uint64_t(total), next, ctx, &out, d)
	})
	return int(out), err
}

// Stratified calls the corresponding Rust sampler; see package sampling for its input contract.
func Stratified(out []float64, rng sampling.RandomSource) error {
	return invoke(rng, "out,out_len,next_u64,ctx,detail", func(next C.rm_sampling_next_u64, ctx unsafe.Pointer, d *C.rm_sampling_error_detail) C.int32_t {
		return C.rm_sampling_stratified((*C.double)(pointer(out)), C.size_t(len(out)), next, ctx, d)
	})
}

// LatinHypercube calls the corresponding Rust sampler; see package sampling for its input contract.
func LatinHypercube(n int, out []float64, perm []uint32, rng sampling.RandomSource) error {
	return invoke(rng, "n,out,out_len,perm,perm_len,next_u64,ctx,detail", func(next C.rm_sampling_next_u64, ctx unsafe.Pointer, d *C.rm_sampling_error_detail) C.int32_t {
		return C.rm_sampling_latin_hypercube(C.size_t(n), (*C.double)(pointer(out)), C.size_t(len(out)), (*C.uint32_t)(pointer(perm)), C.size_t(len(perm)), next, ctx, d)
	})
}

// StratifiedF32 calls the corresponding Rust sampler; see package sampling for its input contract.
func StratifiedF32(out []float32, rng sampling.RandomSource) error {
	return invoke(rng, "out,out_len,next_u64,ctx,detail", func(next C.rm_sampling_next_u64, ctx unsafe.Pointer, d *C.rm_sampling_error_detail) C.int32_t {
		return C.rm_sampling_stratified_f32((*C.float)(pointer(out)), C.size_t(len(out)), next, ctx, d)
	})
}

// LatinHypercubeF32 calls the corresponding Rust sampler; see package sampling for its input contract.
func LatinHypercubeF32(n int, out []float32, perm []uint32, rng sampling.RandomSource) error {
	return invoke(rng, "n,out,out_len,perm,perm_len,next_u64,ctx,detail", func(next C.rm_sampling_next_u64, ctx unsafe.Pointer, d *C.rm_sampling_error_detail) C.int32_t {
		return C.rm_sampling_latin_hypercube_f32(C.size_t(n), (*C.float)(pointer(out)), C.size_t(len(out)), (*C.uint32_t)(pointer(perm)), C.size_t(len(perm)), next, ctx, d)
	})
}
