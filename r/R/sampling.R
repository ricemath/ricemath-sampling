# Random sources, the error condition and one R function for each function of the C library.
# 64-bit whole numbers (bits, counts, items) go in as numbers up to 2^53 or as hex text,
# and come out as hex text of 16 digits. Use rm_u64_to_number() to read one as a number.

#' @noRd
.rm_run <- function(name, args, rng, single = FALSE) {
  if (!is.logical(single) || length(single) != 1L || is.na(single)) {
    stop("`single` must be TRUE or FALSE", call. = FALSE)
  }
  res <- .Call(C_rm_call, if (single) paste0(name, "_f32") else name, args, rng)
  if (res$status != 0L) {
    kind <- .Call(C_rm_error_kind, res$status %% 256L)
    msg <- if (nzchar(res$reason)) res$reason else paste("error of kind", kind$name)
    stop(structure(
      class = c("ricemath_error", "error", "condition"),
      list(
        message = sprintf("%s: %s", name, msg),
        call = sys.call(-1L),
        status = res$status,
        kind = kind$kind,
        kind_name = kind$name,
        field = res$field,
        reason = res$reason
      )
    ))
  }
  res$value
}

#' Random sources
#'
#' A random source gives the 64 random bits that every sampler needs.
#' `rm_rng_splitmix` makes a source from a seed. `rm_rng_words` replays the words that
#' you give, in order. A replay source that has no word left gives an error.
#' @param seed One whole number (or hex text) for the seed.
#' @param words 64-bit words: numbers up to 2^53 or hex text.
#' @param rng A random source.
#' @return An object of class `ricemath_rng`.
#' @name rm_rng
NULL

#' @rdname rm_rng
#' @export
rm_rng_splitmix <- function(seed) {
  structure(list(ptr = .Call(C_rm_rng_new, 1L, seed)), class = "ricemath_rng")
}

#' @rdname rm_rng
#' @export
rm_rng_words <- function(words) {
  structure(list(ptr = .Call(C_rm_rng_new, 0L, words)), class = "ricemath_rng")
}

#' @rdname rm_rng
#' @export
rm_words_left <- function(rng) {
  .Call(C_rm_rng_left, .rm_ptr(rng))
}

.rm_ptr <- function(rng) {
  if (!inherits(rng, "ricemath_rng")) {
    stop("`rng` must be a random source made by rm_rng_splitmix() or rm_rng_words()", call. = FALSE)
  }
  rng$ptr
}

#' Read 64-bit hex text as a number
#'
#' @param x Hex text of 1 to 16 digits.
#' @return A number. It is exact only up to 2^53.
#' @export
rm_u64_to_number <- function(x) {
  vapply(strsplit(sub("^0[xX]", "", x), ""), function(d) {
    sum((match(tolower(d), c(0:9, letters[1:6])) - 1) * 16^(rev(seq_along(d)) - 1))
  }, numeric(1))
}

#' Version of the C library
#' @return One text.
#' @export
rm_version <- function() .Call(C_rm_version)

.rm_nr <- function(name, args, single = FALSE) .rm_run(name, args, NULL, single)
.rm_r <- function(name, args, rng, single) .rm_run(name, args, .rm_ptr(rng), single)

#' Distribution samplers
#'
#' Each function gives one random number. With `single = TRUE` the library works in
#' 32-bit floats and the answer is that float as a number.
#' @param mean,standard_deviation,a,rate,shape,scale,location,b,degrees_of_freedom,d1,d2,lower,upper,std_dev
#'   Numbers that set the pattern.
#' @param rng A random source.
#' @param single Use the 32-bit float version.
#' @return One number.
#' @name distributions
NULL

#' @rdname distributions
#' @export
rm_standard_normal <- function(rng, single = FALSE) .rm_r("standard_normal", list(), rng, single)
#' @rdname distributions
#' @export
rm_normal <- function(mean, standard_deviation, rng, single = FALSE) .rm_r("normal", list(mean, standard_deviation), rng, single)
#' @rdname distributions
#' @export
rm_normal_tail <- function(a, rng, single = FALSE) .rm_r("normal_tail", list(a), rng, single)
#' @rdname distributions
#' @export
rm_normal_truncated <- function(lower, upper, rng, single = FALSE) .rm_r("normal_truncated", list(lower, upper), rng, single)
#' @rdname distributions
#' @export
rm_normal_between <- function(mean, std_dev, lower, upper, rng, single = FALSE) .rm_r("normal_between", list(mean, std_dev, lower, upper), rng, single)
#' @rdname distributions
#' @export
rm_exponential <- function(rate, rng, single = FALSE) .rm_r("exponential", list(rate), rng, single)
#' @rdname distributions
#' @export
rm_weibull <- function(shape, scale, rng, single = FALSE) .rm_r("weibull", list(shape, scale), rng, single)
#' @rdname distributions
#' @export
rm_gumbel <- function(location, scale, rng, single = FALSE) .rm_r("gumbel", list(location, scale), rng, single)
#' @rdname distributions
#' @export
rm_logistic <- function(location, scale, rng, single = FALSE) .rm_r("logistic", list(location, scale), rng, single)
#' @rdname distributions
#' @export
rm_cauchy <- function(location, scale, rng, single = FALSE) .rm_r("cauchy", list(location, scale), rng, single)
#' @rdname distributions
#' @export
rm_pareto <- function(shape, scale, rng, single = FALSE) .rm_r("pareto", list(shape, scale), rng, single)
#' @rdname distributions
#' @export
rm_von_mises <- function(location, concentration, rng, single = FALSE) .rm_r("von_mises", list(location, concentration), rng, single)
#' @rdname distributions
#' @export
rm_gamma <- function(shape, scale, rng, single = FALSE) .rm_r("gamma", list(shape, scale), rng, single)
#' @rdname distributions
#' @export
rm_beta <- function(a, b, rng, single = FALSE) .rm_r("beta", list(a, b), rng, single)
#' @rdname distributions
#' @export
rm_chi_squared <- function(degrees_of_freedom, rng, single = FALSE) .rm_r("chi_squared", list(degrees_of_freedom), rng, single)
#' @rdname distributions
#' @export
rm_student_t <- function(degrees_of_freedom, rng, single = FALSE) .rm_r("student_t", list(degrees_of_freedom), rng, single)
#' @rdname distributions
#' @export
rm_fisher_f <- function(d1, d2, rng, single = FALSE) .rm_r("fisher_f", list(d1, d2), rng, single)
#' @rdname distributions
#' @export
rm_uniform_fine <- function(rng, single = FALSE) .rm_r("uniform_fine", list(), rng, single)

#' Uniform number from given bits
#' @param bits 64 random bits: a number up to 2^53 or hex text.
#' @param single Use the 32-bit float version.
#' @return A number between 0 and 1, never 0 and never 1.
#' @export
rm_uniform_open <- function(bits, single = FALSE) .rm_nr("uniform_open", list(bits), single)

#' Counts and yes or no draws
#'
#' @param p Chance of yes, between 0 and 1.
#' @param numerator,denominator The chance as a ratio of whole numbers.
#' @param n,population,successes,draws Whole numbers (numbers up to 2^53 or hex text).
#' @param mean Mean count.
#' @param weights Chances (numbers).
#' @param out_len Number of results.
#' @param rng A random source.
#' @param single Use the 32-bit float version.
#' @return `rm_bernoulli` and `rm_bernoulli_ratio` give 0 or 1. The others give counts as hex text.
#' @name discrete
NULL

#' @rdname discrete
#' @export
rm_bernoulli <- function(p, rng, single = FALSE) .rm_r("bernoulli", list(p), rng, single)
#' @rdname discrete
#' @export
rm_bernoulli_ratio <- function(numerator, denominator, rng) .rm_r("bernoulli_ratio", list(numerator, denominator), rng, FALSE)
#' @rdname discrete
#' @export
rm_geometric <- function(p, rng, single = FALSE) .rm_r("geometric", list(p), rng, single)
#' @rdname discrete
#' @export
rm_poisson <- function(mean, rng, single = FALSE) .rm_r("poisson", list(mean), rng, single)
#' @rdname discrete
#' @export
rm_binomial <- function(n, p, rng, single = FALSE) .rm_r("binomial", list(n, p), rng, single)
#' @rdname discrete
#' @export
rm_hypergeometric <- function(population, successes, draws, rng) .rm_r("hypergeometric", list(population, successes, draws), rng, FALSE)
#' @rdname discrete
#' @export
rm_multinomial <- function(n, weights, out_len, rng, single = FALSE) .rm_r("multinomial", list(n, weights, out_len), rng, single)
#' @rdname discrete
#' @export
rm_uniform_below <- function(n, rng) .rm_r("uniform_below", list(n), rng, FALSE)

#' Shuffles and subsets
#'
#' @param items 64-bit items (numbers up to 2^53 or hex text).
#' @param n Size of the set to choose from.
#' @param out_len Number of results.
#' @param seen,item,len,keys,weight,k,w State and values of a reservoir.
#' @param rng A random source.
#' @param single Use the 32-bit float version.
#' @return The new items as hex text, or a list with the new state.
#' @name subsets
NULL

#' @rdname subsets
#' @export
rm_shuffle <- function(items, rng) .rm_r("shuffle", list(items), rng, FALSE)
#' @rdname subsets
#' @export
rm_choose_sorted <- function(n, out_len, rng) .rm_r("choose_sorted", list(n, out_len), rng, FALSE)
#' @rdname subsets
#' @export
rm_reservoir_offer <- function(items, seen, item, rng) .rm_r("reservoir_offer", list(items, seen, item), rng, FALSE)
#' @rdname subsets
#' @export
rm_weighted_reservoir_offer <- function(items, keys, len, item, weight, rng, single = FALSE) .rm_r("weighted_reservoir_offer", list(items, keys, len, item, weight), rng, single)
#' @rdname subsets
#' @export
rm_reservoir_skip_start <- function(k, rng, single = FALSE) .rm_r("reservoir_skip_start", list(k), rng, single)
#' @rdname subsets
#' @export
rm_reservoir_skip_next <- function(k, w, rng, single = FALSE) .rm_r("reservoir_skip_next", list(k, w), rng, single)

#' Alias tables
#'
#' @param weights Weights: whole numbers for `rm_alias_build`, numbers for the `float` versions.
#' @param threshold,alias,total A table made by `rm_alias_build`.
#' @param rng A random source.
#' @param single Use the 32-bit float version.
#' @return A list with the table, or the picked index.
#' @name alias
NULL

#' @rdname alias
#' @export
rm_alias_build <- function(weights) .rm_nr("alias_build", list(weights))
#' @rdname alias
#' @export
rm_alias_sample <- function(threshold, alias, total, rng) .rm_r("alias_sample", list(threshold, alias, total), rng, FALSE)
#' @rdname alias
#' @export
rm_alias_weights_from_float <- function(weights, single = FALSE) .rm_nr("alias_weights_from_float", list(weights), single)
#' @rdname alias
#' @export
rm_alias_build_float <- function(weights, single = FALSE) .rm_nr("alias_build_float", list(weights), single)

#' Designs and vectors
#'
#' @param n,k,d Sizes (whole numbers).
#' @param out_len Number of results; for `rm_jittered_grid` the default is `k^d * d`.
#' @param covariance,lower,mean,alpha Numbers.
#' @param lower_len Size of the answer of `rm_cholesky_lower`; the default is `n * n`.
#' @param rng A random source.
#' @param single Use the 32-bit float version.
#' @return A numeric vector.
#' @name designs
NULL

#' @rdname designs
#' @export
rm_stratified <- function(out_len, rng, single = FALSE) .rm_r("stratified", list(out_len), rng, single)
#' @rdname designs
#' @export
rm_latin_hypercube <- function(n, out_len, rng, single = FALSE) .rm_r("latin_hypercube", list(n, out_len), rng, single)
#' @rdname designs
#' @export
rm_latin_hypercube_centered <- function(n, out_len, rng, single = FALSE) .rm_r("latin_hypercube_centered", list(n, out_len), rng, single)
#' @rdname designs
#' @export
rm_jittered_grid <- function(k, d, rng, single = FALSE, out_len = k^d * d) .rm_r("jittered_grid", list(k, d, out_len), rng, single)
#' @rdname designs
#' @export
rm_cholesky_lower <- function(covariance, n, lower_len = n * n, single = FALSE) .rm_nr("cholesky_lower", list(covariance, n, lower_len), single)
#' @rdname designs
#' @export
rm_multivariate_normal <- function(mean, lower, out_len, rng, single = FALSE) .rm_r("multivariate_normal", list(mean, lower, out_len), rng, single)
#' @rdname designs
#' @export
rm_unit_sphere <- function(out_len, rng, single = FALSE) .rm_r("unit_sphere", list(out_len), rng, single)
#' @rdname designs
#' @export
rm_unit_ball <- function(out_len, rng, single = FALSE) .rm_r("unit_ball", list(out_len), rng, single)
#' @rdname designs
#' @export
rm_dirichlet <- function(alpha, rng, single = FALSE) .rm_r("dirichlet", list(alpha), rng, single)
