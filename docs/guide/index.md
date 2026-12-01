# Guide index: which function do I need?

Find the page for the random sample you want: normal, exponential, gamma, beta, Poisson, weighted choice, random subset, Latin hypercube and more. Each page has a runnable example, input ranges and units, errors and reported accuracy.
All pages are listed below. No page is still to write.

## What you can compute

- [Uniform random numbers, unbiased integers and a shuffle](uniform-random-numbers-integers-and-shuffle.md): uniform values in (0, 1), an unbiased integer below n, and a Fisher and Yates shuffle.
- [Exponential, Weibull, Gumbel, logistic, Cauchy and Pareto samples by inversion](inversion-sampling-exponential-weibull-gumbel-logistic-cauchy-pareto.md): waiting times, lifetimes, extremes and heavy tails.
- [Normal (Gaussian) random numbers and the normal tail, by ziggurat](normal-random-numbers-with-ziggurat.md): normal samples with a mean and standard deviation, and samples beyond a threshold.
- [Gamma, beta, chi-squared and Student t samples](gamma-beta-chi-squared-student-t-samples.md): gamma waiting times, beta fractions and test statistics.
- [Bernoulli trials, geometric, Poisson and binomial counts](bernoulli-binomial-poisson-geometric-samples.md): coin flips, failures before a success, and event counts.
- [Weighted random choice with an alias table](weighted-random-choice-with-alias-table.md): pick an index with probability proportional to integer weights.
- [Random subsets, reservoir sampling and weighted reservoir sampling](random-subsets-and-reservoir-sampling.md): k distinct values of n, and samples of a stream.
- [Latin hypercube and stratified sampling](latin-hypercube-and-stratified-sampling.md): space-filling points in [0, 1)^d.

## Which function do I need?

| I want... (or I search for...) | Function | Page |
|---|---|---|
| A uniform random number, uniform on (0, 1), `rand()` | `uniform_open`, `uniform_fine` | [Uniform](uniform-random-numbers-integers-and-shuffle.md) |
| A random integer below n, a die roll, unbiased range | `uniform_below` | [Uniform](uniform-random-numbers-integers-and-shuffle.md) |
| Shuffle a list, random permutation, Fisher-Yates | `shuffle` | [Uniform](uniform-random-numbers-integers-and-shuffle.md) |
| Time between events, waiting time, memoryless | `exponential` | [Inversion](inversion-sampling-exponential-weibull-gumbel-logistic-cauchy-pareto.md) |
| Lifetime, failure time, reliability | `weibull` | [Inversion](inversion-sampling-exponential-weibull-gumbel-logistic-cauchy-pareto.md) |
| Extreme value, maxima | `gumbel` | [Inversion](inversion-sampling-exponential-weibull-gumbel-logistic-cauchy-pareto.md) |
| Logistic or Lorentz-like noise, heavy tail | `logistic`, `cauchy` | [Inversion](inversion-sampling-exponential-weibull-gumbel-logistic-cauchy-pareto.md) |
| Power law, size distribution | `pareto` | [Inversion](inversion-sampling-exponential-weibull-gumbel-logistic-cauchy-pareto.md) |
| Gaussian noise, bell curve, normal with mean and standard deviation | `standard_normal`, `normal` | [Normal](normal-random-numbers-with-ziggurat.md) |
| Normal beyond a threshold, tail of the normal | `normal_tail` | [Normal](normal-random-numbers-with-ziggurat.md) |
| Gamma, Erlang, waiting time for several events | `gamma` | [Gamma and Student t](gamma-beta-chi-squared-student-t-samples.md) |
| A fraction or proportion with a prior | `beta` | [Gamma and Student t](gamma-beta-chi-squared-student-t-samples.md) |
| Chi-squared, variance test statistic | `chi_squared` | [Gamma and Student t](gamma-beta-chi-squared-student-t-samples.md) |
| Student t, t distribution, heavy-tailed noise | `student_t` | [Gamma and Student t](gamma-beta-chi-squared-student-t-samples.md) |
| Coin flip, true with probability p, yes or no | `bernoulli`, `bernoulli_ratio` | [Bernoulli](bernoulli-binomial-poisson-geometric-samples.md) |
| Number of failures before the first success | `geometric` | [Bernoulli](bernoulli-binomial-poisson-geometric-samples.md) |
| Event count, Poisson, number of successes in n trials, binomial | `poisson`, `binomial` (module `bernoulli`) | [Bernoulli](bernoulli-binomial-poisson-geometric-samples.md) |
| Weighted random choice, discrete distribution, roulette wheel, Walker, Vose | `alias_build`, `alias_sample` | [Alias table](weighted-random-choice-with-alias-table.md) |
| Random subset, sample without replacement, k of n | `choose_sorted` | [Subsets](random-subsets-and-reservoir-sampling.md) |
| Sample from a stream of unknown length, reservoir sampling | `reservoir_offer` | [Subsets](random-subsets-and-reservoir-sampling.md) |
| Weighted sample from a stream | `weighted_reservoir_offer` | [Subsets](random-subsets-and-reservoir-sampling.md) |
| Stratified sampling, one value per interval | `stratified` | [Latin hypercube](latin-hypercube-and-stratified-sampling.md) |
| Latin hypercube, LHS, design of experiments, space-filling | `latin_hypercube` | [Latin hypercube](latin-hypercube-and-stratified-sampling.md) |

For input rules and errors common to all functions, see the [README](../../README.md#handle-errors-and-input-rules) and the [function index](../../README.md#function-index).

## Pages still to write

None.
