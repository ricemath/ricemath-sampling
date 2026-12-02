package sampling

// Poisson returns an event count with P(k)=exp(-mean)*mean^k/k!, in count units.
// InvalidInputError names mean unless finite, nonnegative and below 2^M.
// NoConvergenceError reports a round limit; gamma and binomial errors propagate.
func Poisson[T Float](mean T, rng RandomSource) (uint64, error) {
	if !isFinite(mean) || mean < 0 || mean >= scalePow2(T(1), digits[T]()) {
		return 0, &InvalidInputError{Name: "mean", Reason: "must be finite, nonnegative and below 2^M"}
	}
	k := uint64(0)
	for range 1000 {
		if mean <= 16 {
			if mean <= 0 {
				return k, nil
			}
			sum := T(0)
			for range 1000 {
				sum -= ln(UniformFine[T](rng))
				if sum > mean {
					return k, nil
				}
				k++
			}
			break
		}
		m, _ := floorToU64(T(T(7)*mean) / T(8))
		x, err := Gamma(T(m), T(1), rng)
		if err != nil {
			return 0, err
		}
		if x < mean {
			k += m
			mean -= x
		} else {
			b, err := Binomial(m-1, mean/x, rng)
			if err != nil {
				return 0, err
			}
			return k + b, nil
		}
	}
	return 0, &NoConvergenceError{Reason: "Poisson round limit reached"}
}

// Binomial returns successes in n trials, P(k)=C(n,k)*p^k*(1-p)^(n-k), in count units.
// InvalidInputError checks n below 2^M then finite p in [0,1]. Beta errors propagate.
func Binomial[T Float](n uint64, p T, rng RandomSource) (uint64, error) {
	if n >= uint64(1)<<digits[T]() {
		return 0, &InvalidInputError{Name: "n", Reason: "must be below 2^MANTISSA_DIGITS"}
	}
	if !isFinite(p) || p < 0 || p > 1 {
		return 0, &InvalidInputError{Name: "p", Reason: "must be finite and in [0, 1]"}
	}
	k := uint64(0)
	for {
		if p <= 0 || n == 0 {
			return k, nil
		}
		if p >= 1 {
			return k + n, nil
		}
		if n <= 16 {
			break
		}
		a := n/2 + 1
		b := n + 1 - a
		x, err := Beta(T(a), T(b), rng)
		if err != nil {
			return 0, err
		}
		if x >= p {
			n = a - 1
			p /= x
		} else {
			k += a
			n = b - 1
			p = (p - x) / (T(1) - x)
		}
	}
	for range n {
		hit, err := Bernoulli(p, rng)
		if err != nil {
			return 0, err
		}
		if hit {
			k++
		}
	}
	return k, nil
}

func probabilityWord(sig uint64, fracBits, index int) uint64 {
	shift := 64*(index+1) - fracBits
	if shift >= 64 || shift <= -64 {
		return 0
	}
	if shift >= 0 {
		return sig << uint(shift)
	}
	return sig >> uint(-shift)
}

// Bernoulli returns a dimensionless trial with P(true)=p exactly.
// InvalidInputError names p unless finite and in [0,1], before drawing.
// Endpoints draw nothing; matching binary words draw until p ends or a word differs.
func Bernoulli[T Float](p T, rng RandomSource) (bool, error) {
	if !isFinite(p) || p < 0 || p > 1 {
		return false, &InvalidInputError{Name: "p", Reason: "must be finite and in [0, 1]"}
	}
	if p >= 1 {
		return true, nil
	}
	if p <= 0 {
		return false, nil
	}
	sig, exp := decompose(p)
	for index := 0; ; index++ {
		word := rng.NextU64()
		digits := probabilityWord(sig, -exp, index)
		if word != digits {
			return word < digits, nil
		}
		if 64*(index+1) >= -exp {
			return false, nil
		}
	}
}

// BernoulliRatio returns a dimensionless trial with P(true)=numerator/denominator exactly.
// InvalidInputError checks denominator >=1 then numerator <=denominator, before draws.
// UniformBelow errors propagate; valid endpoints also draw.
func BernoulliRatio(numerator, denominator uint64, rng RandomSource) (bool, error) {
	if denominator == 0 {
		return false, &InvalidInputError{Name: "denominator", Reason: "must be at least 1"}
	}
	if numerator > denominator {
		return false, &InvalidInputError{Name: "numerator", Reason: "must be at most the denominator"}
	}
	x, err := UniformBelow(denominator, rng)
	if err != nil {
		return false, err
	}
	return x < numerator, nil
}

// Geometric returns failures before success, floor(ln(U)/ln(1-p)), in count units.
// InvalidInputError names p unless finite and in (0,1]. NoValueError reports a count >=2^64.
// A probability of one draws nothing.
func Geometric[T Float](p T, rng RandomSource) (uint64, error) {
	if !isFinite(p) || p <= 0 || p > 1 {
		return 0, &InvalidInputError{Name: "p", Reason: "must be finite and in (0, 1]"}
	}
	if p >= 1 {
		return 0, nil
	}
	failures := ln(UniformFine[T](rng)) / ln1p(-p)
	if x, ok := floorToU64(failures); ok {
		return x, nil
	}
	return 0, &NoValueError{Reason: "geometric: the value is not below 2^64"}
}

// Hypergeometric returns marked items in draws without replacement, in count units.
// P(k)=C(successes,k)*C(population-successes,draws-k)/C(population,draws).
// InvalidInputError checks successes <=population, draws <=population, then population <2^32.
// NoConvergenceError propagates integer-trial rejection; endpoints draw nothing.
func Hypergeometric(population, successes, draws uint64, rng RandomSource) (uint64, error) {
	if successes > population {
		return 0, &InvalidInputError{Name: "successes", Reason: "must be at most population"}
	}
	if draws > population {
		return 0, &InvalidInputError{Name: "draws", Reason: "must be at most population"}
	}
	if population >= 1<<32 {
		return 0, &InvalidInputError{Name: "population", Reason: "must be below 2^32"}
	}
	count := min(draws, population-draws)
	marked := min(successes, population-successes)
	remaining, hits := population, uint64(0)
	for index := uint64(0); index < count; index++ {
		if marked == 0 {
			break
		}
		if marked == remaining {
			hits += count - index
			break
		}
		hit, err := BernoulliRatio(marked, remaining, rng)
		if err != nil {
			return 0, err
		}
		if hit {
			hits++
			marked--
		}
		remaining--
	}
	if successes > population/2 {
		hits = count - hits
	}
	if draws > population/2 {
		return successes - hits, nil
	}
	return hits, nil
}

// Multinomial writes counts with E[out[i]]=n*weights[i]/sum(weights), in count units.
// InvalidInputError checks n <2^M, finite nonnegative weights with a positive finite sum,
// then matching out length before draws or writes. Binomial errors propagate and can leave
// earlier counts written. Conditional binomials use compensated suffix sums in input order.
func Multinomial[T Float](n uint64, weights []T, out []uint64, rng RandomSource) error {
	if n >= uint64(1)<<digits[T]() {
		return &InvalidInputError{Name: "n", Reason: "must be below 2^MANTISSA_DIGITS"}
	}
	total := multinomialSum(weights)
	if !allValues(weights, func(_ int, w T) bool { return isFinite(w) && w >= 0 }) || !isFinite(total) || total <= 0 {
		return &InvalidInputError{Name: "weights", Reason: "need finite nonnegative weights and positive finite sum"}
	}
	if len(out) != len(weights) {
		return &InvalidInputError{Name: "out", Reason: "length must match weights"}
	}
	left := n
	for i, weight := range weights {
		count := uint64(0)
		if i == len(weights)-1 {
			count = left
		} else if left > 0 && weight > 0 {
			x, err := Binomial(left, fmin(weight/multinomialSum(weights[i:]), T(1)), rng)
			if err != nil {
				return err
			}
			count = x
		}
		out[i] = count
		left -= count
	}
	return nil
}

func multinomialSum[T Float](weights []T) T {
	sum, correction := T(0), T(0)
	for _, weight := range weights {
		adjusted := weight - correction
		updated := sum + adjusted
		correction = (updated - sum) - adjusted
		sum = updated
	}
	return sum
}
