# Given the von Mises reference file of tests/ (read in place), the mean cosine of the draws matches
# I1(k)/I0(k) within 5 standard errors (the bound of the Python and Rust tests).
reference_path <- file.path("..", "..", "..", "tests", "fixtures", "von_mises.tsv")
if (!file.exists(reference_path)) reference_path <- file.path(Sys.getenv("RICEMATH_SAMPLING_ROOT"), "tests", "fixtures", "von_mises.tsv")

test_that("the mean cosine matches the reference file", {
  skip_if(!file.exists(reference_path), "reference file not found")
  lines <- readLines(reference_path)
  lines <- lines[nzchar(lines) & !startsWith(lines, "#")]
  expect_gte(length(lines), 5L)
  draws <- 20000L
  bound <- 5 * 0.71 / sqrt(draws)
  for (line in lines) {
    cols <- strsplit(line, "\t", fixed = TRUE)[[1]]
    k <- as.numeric(cols[2])
    rng <- rm_rng_splitmix(11)
    x <- vapply(seq_len(draws), function(i) rm_von_mises(0, k, rng), 0)
    expect_true(all(x > -pi - 1e-12 & x <= pi))
    expect_lt(abs(mean(cos(x)) - as.numeric(cols[3])), bound)
  }
})

test_that("the single form is in range", {
  x <- rm_von_mises(0.5, 2, rm_rng_splitmix(3), single = TRUE)
  expect_true(x > -pi && x <= pi)
})

test_that("a bad input gives a ricemath_error with the field", {
  e <- tryCatch(rm_von_mises(0, -1, rm_rng_splitmix(3)), error = function(e) e)
  expect_s3_class(e, "ricemath_error")
  expect_gt(e$status, 0L)
  expect_identical(e$field, "concentration")
  expect_true(is.numeric(rm_von_mises(0, 1, rm_rng_splitmix(3))))
})

test_that("a source with no word left gives an R error and no crash", {
  expect_error(rm_von_mises(0, 1, rm_rng_words(character())), "ran out")
})
