package sampling

import "math/bits"

func aliasInvalid(name, reason string) error { return &InvalidInputError{Name: name, Reason: reason} }

func aliasWeightsTotal(weights []uint64) (uint64, error) {
	if len(weights) == 0 {
		return 0, aliasInvalid("weights", "must not be empty")
	}
	if uint64(len(weights)) > uint64(^uint32(0)) {
		return 0, aliasInvalid("weights", "length must be below 2^32")
	}
	total := uint64(0)
	for _, w := range weights {
		var carry uint64
		total, carry = bits.Add64(total, w, 0)
		if carry != 0 {
			return 0, aliasInvalid("weights", "sum must be below 2^64")
		}
	}
	if total == 0 {
		return 0, aliasInvalid("weights", "sum must be at least 1")
	}
	return total, nil
}

// AliasBuild builds dimensionless exact probabilities P(i)=weights[i]/sum(weights).
// It returns the sum and writes caller slices without allocating. InvalidInputError
// checks weights (nonempty, length below 2^32, sum in 1..2^64), then threshold,
// alias, work (equal lengths), before writing anything.
func AliasBuild(weights, threshold []uint64, alias, work []uint32) (uint64, error) {
	total, err := aliasWeightsTotal(weights)
	if err != nil {
		return 0, err
	}
	n := len(weights)
	for _, s := range []struct {
		name   string
		length int
	}{{"threshold", len(threshold)}, {"alias", len(alias)}, {"work", len(work)}} {
		if s.length != n {
			return 0, aliasInvalid(s.name, "length must equal the number of weights")
		}
	}
	small, large := 0, 0
	for i, w := range weights {
		hi, lo := bits.Mul64(w, uint64(n))
		if hi == 0 && lo < total {
			work[small] = uint32(i)
			threshold[i] = lo
			small++
		} else {
			work[n-1-large] = uint32(i)
			large++
		}
	}
	small, large = aliasPair(weights, threshold, alias, work, total, small, large)
	for _, span := range [][2]int{{n - large, n}, {0, small}} {
		for k := span[0]; k < span[1]; k++ {
			i := work[k]
			threshold[i] = total
			alias[i] = i
		}
	}
	return total, nil
}

func aliasPair(weights, threshold []uint64, alias, work []uint32, total uint64, small, large int) (int, int) {
	n := len(weights)
	var hi, lo uint64
	rest := false
	for small > 0 && large > 0 {
		small--
		l, g := work[small], work[n-large]
		if !rest {
			hi, lo = bits.Mul64(weights[g], uint64(n))
		}
		alias[l] = g
		var borrow uint64
		lo, borrow = bits.Sub64(lo, total-threshold[l], 0)
		hi, _ = bits.Sub64(hi, 0, borrow)
		if hi == 0 && lo < total {
			threshold[g] = lo
			large--
			work[small] = g
			small++
			rest = false
		} else {
			rest = true
		}
	}
	return small, large
}

// AliasSample returns a dimensionless index with P(i)=weights[i]/total from a built table.
// It draws UniformBelow(n), then UniformBelow(total), even for a full column.
// InvalidInputError checks threshold nonempty, alias length, total positive before
// draws, and the selected alias after draws. NoConvergenceError propagates.
func AliasSample(threshold []uint64, alias []uint32, total uint64, rng RandomSource) (int, error) {
	if len(threshold) == 0 {
		return 0, aliasInvalid("threshold", "must not be empty")
	}
	if len(alias) != len(threshold) {
		return 0, aliasInvalid("alias", "length must equal the number of thresholds")
	}
	if total == 0 {
		return 0, aliasInvalid("total", "must be at least 1")
	}
	i, err := UniformBelow(uint64(len(threshold)), rng)
	if err != nil {
		return 0, err
	}
	r, err := UniformBelow(total, rng)
	if err != nil {
		return 0, err
	}
	if i > uint64(^uint(0)>>1) {
		return 0, aliasInvalid("threshold", "index does not fit")
	}
	index := int(i)
	if index < 0 || index >= len(threshold) || index >= len(alias) {
		return 0, aliasInvalid("threshold", "index does not fit")
	}
	if r < threshold[index] {
		return index, nil
	}
	choice := uint64(alias[index])
	if choice > uint64(^uint(0)>>1) || choice >= uint64(len(threshold)) {
		return 0, aliasInvalid("alias", "must name an index below the table length")
	}
	return int(choice), nil
}

// AliasWeightsFromFloat writes floor(weight*2^s) for the largest shared binary shift
// whose sum is below 2^64; weights have any common unit, scaled values are counts.
// It returns the count of weights with discarded fractional bits. InvalidInputError
// checks nonempty weights, scaled length, finite nonnegative weights, then positive sum.
func AliasWeightsFromFloat[T Float](weights []T, scaled []uint64) (uint32, error) {
	if len(weights) == 0 {
		return 0, aliasInvalid("weights", "must not be empty")
	}
	if len(scaled) != len(weights) {
		return 0, aliasInvalid("scaled", "length must equal the number of weights")
	}
	positive := false
	for _, w := range weights {
		if !isFinite(w) || w < 0 {
			return 0, aliasInvalid("weights", "must be finite and nonnegative")
		}
		positive = positive || w > 0
	}
	if !positive {
		return 0, aliasInvalid("weights", "sum must be positive")
	}
	shift := -2200
	for !aliasScaleOverflows(weights, shift) {
		shift++
	}
	shift--
	var lost uint32
	for i, w := range weights {
		sig, exponent := decompose(w)
		power := exponent + shift
		switch {
		case sig == 0:
			scaled[i] = 0
		case power >= 0:
			scaled[i] = sig << uint(power)
		default:
			count := uint(-power)
			scaled[i] = sig >> count
			if count >= 64 || sig&((uint64(1)<<count)-1) != 0 {
				if lost < ^uint32(0) {
					lost++
				}
			}
		}
	}
	return lost, nil
}

func aliasScaleOverflows[T Float](weights []T, shift int) bool {
	var sum uint64
	for _, w := range weights {
		sig, exponent := decompose(w)
		power := exponent + shift
		// The Rust shift search ignores fractional terms, including their integer parts.
		if sig == 0 || power < 0 {
			continue
		}
		if power >= 64 || sig > (^uint64(0)>>uint(power)) {
			return true
		}
		var carry uint64
		sum, carry = bits.Add64(sum, sig<<uint(power), 0)
		if carry != 0 {
			return true
		}
	}
	return false
}

// AliasBuildFloat scales weights then builds P(i)=scaled[i]/sum(scaled) in caller slices.
// Weights have any common unit; outputs are counts and dimensionless indices.
// InvalidInputError propagates from AliasWeightsFromFloat, then AliasBuild, in order.
func AliasBuildFloat[T Float](weights []T, scaled, threshold []uint64, alias, work []uint32) (uint64, error) {
	if _, err := AliasWeightsFromFloat(weights, scaled); err != nil {
		return 0, err
	}
	return AliasBuild(scaled, threshold, alias, work)
}
