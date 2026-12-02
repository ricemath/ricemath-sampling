package sampling

import "math/bits"

// RandomSource supplies independent uniform 64-bit words; quality is unchecked.
// Words are dimensionless and NextU64 cannot report an error.
type RandomSource interface{ NextU64() uint64 }

// BelowRoundLimit is the maximum number of words drawn by UniformBelow.
const BelowRoundLimit = 64

func exactFromU64[T Float](v uint64) T {
	return scalePow2(fromU32[T](uint32(v>>32)), 32) + fromU32[T](uint32(v&0xffffffff))
}

// UniformOpen returns the dimensionless (2*j+1)*2^-M, j=bits>>(65-M),
// M=53 or 24. It uses no source, never returns 0 or 1, and has no errors.
func UniformOpen[T Float](bits uint64) T {
	m := digits[T]()
	j := bits >> (65 - m)
	return scalePow2(exactFromU64[T](2*j+1), -m)
}

// UniformFine returns a dimensionless uniform real truncated to T in (0,1).
// Leading zero bits z choose the binade, then a further word supplies t:
// (2^(M-1)+t)*2^(-M-z), with z limitped at 1021 or 125. No errors occur;
// even an all-zero source terminates at the smallest positive normal value.
func UniformFine[T Float](rng RandomSource) T {
	m, limit := digits[T](), 1021
	if is32[T]() {
		limit = 125
	}
	zeros := 0
	for {
		w := rng.NextU64()
		if w != 0 {
			zeros += bits.LeadingZeros64(w)
			break
		}
		zeros += 64
		if zeros >= limit {
			break
		}
	}
	if zeros > limit {
		zeros = limit
	}
	t := rng.NextU64() >> (65 - m)
	return scalePow2(exactFromU64[T]((uint64(1)<<(m-1))|t), -m-zeros)
}

// UniformBelow returns a dimensionless unbiased integer in [0,n).
// It multiplies a word by n and rejects low halves below 2^64 mod n.
// InvalidInputError names n when zero (without a draw); NoConvergenceError
// follows 64 rejected words. Even n=1 draws one word.
func UniformBelow(n uint64, rng RandomSource) (uint64, error) {
	if n == 0 {
		return 0, &InvalidInputError{Name: "n", Reason: "must be at least 1"}
	}
	hi, lo := bits.Mul64(rng.NextU64(), n)
	if lo < n {
		threshold := (-n) % n
		rounds := 1
		for lo < threshold {
			if rounds >= BelowRoundLimit {
				return 0, &NoConvergenceError{Reason: "uniform_below: every word was rejected"}
			}
			hi, lo = bits.Mul64(rng.NextU64(), n)
			rounds++
		}
	}
	return hi, nil
}

// Shuffle permutes items in place, preserving their units: for i=len-1 down
// to 1, swap i with UniformBelow(i+1). Each permutation has probability 1/len!.
// Empty and singleton slices draw nothing. NoConvergenceError propagates;
// on error items may be partly shuffled. Go slice lengths always fit uint64.
func Shuffle[V any](items []V, rng RandomSource) error {
	for i := len(items) - 1; i > 0; i-- {
		j, err := UniformBelow(uint64(i)+1, rng)
		if err != nil {
			return err
		}
		items[i], items[j] = items[j], items[i]
	}
	return nil
}
