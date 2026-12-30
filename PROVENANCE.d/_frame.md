# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.3.0 | BSD-3-Clause | documentation | the oracle (routes O and S) and the ziggurat table, imported by `tools/oracle/methods.py`, `tables.py` and `gen_fixtures.py` |
| numpy | 2.3.5 | BSD-3-Clause | documentation | the float64 and float32 mirror of the methods (route X values of the non-inversion samplers, tolerance factors) |
| scipy | 1.16.3 | BSD-3-Clause | documentation | route X values of the inversion samplers (`scipy.stats` `ppf`, `isf`) and the distribution functions of the Kolmogorov-Smirnov tests of route S; called, source not read |
| Marsaglia and Tsang (2000), ziggurat and gamma papers | as published | papers (cite) | text | the ziggurat and the gamma method; not read for the seed (`read: none`) |
| Robert (1995) | as published | paper (cite) | text | exponential rejection for the normal tail; not read for the seed (`read: none`) |
| Walker (1977); Vose (1991) | as published | papers (cite) | text | the alias method; not read for the seed (`read: none`) |
| Lemire (2019); Fisher and Yates (1938); Durstenfeld (1964) | as published | papers (cite) | text | unbiased integers and the shuffle; not read for the seed (`read: none`) |
| Bentley and Floyd (1987); Vitter (1985); Efraimidis and Spirakis (2006) | as published | papers (cite) | text | subsets, reservoirs, weighted reservoirs; not read for the seed (`read: none`) |
| McKay, Beckman and Conover (1979); Devroye (1986); Downey (2007) | as published | paper and book (cite) | text | Latin hypercube samples, inversion and exact Bernoulli trials, the fine uniform value; not read for the seed (`read: none`) |
| Li (1994), ACM TOMS, Algorithm L | as published | paper (cite) | text | the skip reservoir (`reservoir_skip_start`, `reservoir_skip_next`); not read (`read: none`, locator `missing`) |
| Muller (1959), CACM | as published | paper (cite) | text | points on the unit sphere and in the unit ball; not read (`read: none`, locator `missing`) |
<!-- parts -->

## Citations of the methods

The crate records every source below as `read: none` (no source text was read) with the locator
`missing`. The methods were written from the mathematics. See also `NOTICE`.

| Method | Source | Read |
|---|---|---|
| Inversion; geometric; Bernoulli bit comparison; Poisson and binomial splitting | Devroye, L. (1986), Non-Uniform Random Variate Generation | none |
| Normal ziggurat | Marsaglia, G. and Tsang, W. W. (2000), The ziggurat method for generating random variables | none |
| Normal tail | Robert, C. P. (1995), Simulation of truncated normal variables | none |
| Gamma | Marsaglia, G. and Tsang, W. W. (2000), A simple method for generating gamma variables | none |
| Fine uniform value | Downey, A. B. (2007), Generating pseudo-random floating-point values | none |
| Unbiased integer | Lemire, D. (2019), Fast random integer generation in an interval | none |
| Shuffle | Fisher, R. A. and Yates, F. (1938); Durstenfeld, R. (1964), Algorithm 235 | none |
| Alias table | Walker, A. J. (1977), An efficient method for generating discrete random variables with general distributions; Vose, M. D. (1991), A linear algorithm for generating random numbers with a given distribution | none |
| Random subset | Bentley, J. and Floyd, R. (1987), Programming pearls: a sample of brilliance | none |
| Reservoir sampling | Vitter, J. S. (1985), Random sampling with a reservoir | none |
| Weighted reservoir | Efraimidis, P. S. and Spirakis, P. G. (2006), Weighted random sampling with a reservoir | none |
| Latin hypercube | McKay, M. D., Beckman, R. J. and Conover, W. J. (1979), A comparison of three methods for selecting values of input variables in the analysis of output from a computer code | none |
| Von Mises directions (wrapped Cauchy rejection, idea only) | Best, D. J. and Fisher, N. I. (1979), the rejection idea for the von Mises distribution; the steps of `src/directional.rs` were derived for SAMPLING-VON-MISES-RS from the task text, and no text of the paper was read | none

Licence of the crate: MIT OR Apache-2.0.

Microsoft Excel C API reference (public documentation on Microsoft Learn): used for interoperability facts only (function numbers, type codes, structure layouts, calling conventions); no documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04.

The Rust code is written new from the mathematics. The exact uniform values (`uniform_open` on the grid
`(2 j + 1) 2^-M`, `uniform_fine` from leading zero bits and a significand word), the two-sided tail
probability `p = uniform_fine / 2`, the `ln_1p` forms of the quantiles, the word comparison of the exact
Bernoulli trial and the integer alias table were derived in the seed session and checked against the
oracle. The ziggurat table was computed in mpmath by bisection for the tail point `r` and checked by the
equal-area condition of every layer.

The oracle environment `ricemath-oracles` of the owner's machine was not used: none of its packages has an
independent sampler that replays the words of a caller's source, and its scipy gives the same route X as the
system scipy. All fixture values come from the system Python of the seed machine (Python 3.14.4 and the
versions above). No code of a package of that environment was read.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library or of
Numerical Recipes, and did not read the source of `rand`, `rand_distr`, numpy's random generators or scipy,
while writing this repository. Nothing was downloaded.
