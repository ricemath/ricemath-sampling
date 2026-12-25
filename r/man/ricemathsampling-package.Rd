\name{ricemathsampling-package}
\alias{ricemathsampling-package}
\alias{ricemathsampling}
\alias{rm_rng_splitmix}
\alias{rm_rng_words}
\alias{rm_words_left}
\alias{rm_u64_to_number}
\alias{rm_version}
\alias{rm_standard_normal}
\alias{rm_normal}
\alias{rm_normal_tail}
\alias{rm_normal_truncated}
\alias{rm_normal_between}
\alias{rm_exponential}
\alias{rm_weibull}
\alias{rm_gumbel}
\alias{rm_logistic}
\alias{rm_cauchy}
\alias{rm_pareto}
\alias{rm_von_mises}
\alias{rm_gamma}
\alias{rm_beta}
\alias{rm_chi_squared}
\alias{rm_student_t}
\alias{rm_fisher_f}
\alias{rm_uniform_fine}
\alias{rm_uniform_open}
\alias{rm_bernoulli}
\alias{rm_bernoulli_ratio}
\alias{rm_geometric}
\alias{rm_poisson}
\alias{rm_binomial}
\alias{rm_hypergeometric}
\alias{rm_multinomial}
\alias{rm_uniform_below}
\alias{rm_shuffle}
\alias{rm_choose_sorted}
\alias{rm_reservoir_offer}
\alias{rm_weighted_reservoir_offer}
\alias{rm_reservoir_skip_start}
\alias{rm_reservoir_skip_next}
\alias{rm_alias_build}
\alias{rm_alias_sample}
\alias{rm_alias_weights_from_float}
\alias{rm_alias_build_float}
\alias{rm_stratified}
\alias{rm_latin_hypercube}
\alias{rm_latin_hypercube_centered}
\alias{rm_jittered_grid}
\alias{rm_cholesky_lower}
\alias{rm_multivariate_normal}
\alias{rm_unit_sphere}
\alias{rm_unit_ball}
\alias{rm_dirichlet}
\title{Random numbers and samples from the ricemath-sampling library}
\description{
Each function turns the random bits of a random source into one kind of sample.
Make a source with \code{rm_rng_splitmix(seed)} or replay given words with \code{rm_rng_words(words)}.
Every sampler takes the source as \code{rng}. With \code{single = TRUE} the library works in
32-bit floats. 64-bit whole numbers go in as numbers up to 2^53 or as hex text, and come out as hex
text of 16 digits (read one with \code{rm_u64_to_number}).
A value that the library rejects gives an error of class \code{ricemath_error} with the fields
\code{status}, \code{kind_name}, \code{field} and \code{reason}.
}
\usage{
rm_rng_splitmix(seed)
rm_rng_words(words)
rm_words_left(rng)
rm_u64_to_number(x)
rm_version()
rm_standard_normal(rng, single = FALSE)
rm_normal(mean, standard_deviation, rng, single = FALSE)
rm_exponential(rate, rng, single = FALSE)
rm_gamma(shape, scale, rng, single = FALSE)
rm_beta(a, b, rng, single = FALSE)
rm_uniform_open(bits, single = FALSE)
rm_uniform_below(n, rng)
rm_shuffle(items, rng)
rm_choose_sorted(n, out_len, rng)
rm_alias_build(weights)
rm_alias_sample(threshold, alias, total, rng)
rm_stratified(out_len, rng, single = FALSE)
rm_latin_hypercube(n, out_len, rng, single = FALSE)
}
\arguments{
\item{seed, words, x, rng, single, mean, standard_deviation, rate, shape, scale, a, b, bits, n,
items, out_len, weights, threshold, alias, total}{See the description. The other functions of the
package take the same kinds of arguments; the names are in the user page of the package.}
}
\value{One number, a vector or a list, as the user page says for each function.}
\examples{
rng <- rm_rng_splitmix(42)
rm_normal(0, 1, rng)
rm_shuffle(1:5, rng)
}
