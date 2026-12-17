test_that("input the C library rejects gives an R error and the process goes on", {
  rng <- rm_rng_splitmix(1)
  e <- tryCatch(rm_exponential(-1, rng), error = function(e) e)
  expect_s3_class(e, "ricemath_error")
  expect_gt(e$status, 0L)
  expect_true(nzchar(e$kind_name))
  expect_true(is.numeric(rm_exponential(1, rng)))
})

test_that("bad R arguments give R errors", {
  rng <- rm_rng_splitmix(1)
  expect_error(rm_normal("a", 1, rng))
  expect_error(rm_normal(0, 1, NULL), "random source")
  expect_error(rm_uniform_below("xyz", rng), "hex")
  expect_error(rm_uniform_below(-1, rng))
  expect_error(rm_choose_sorted(5, 1.5, rng))
  expect_error(rm_normal(0, 1, rng, single = NA))
})

test_that("a replay source that has no word left gives an error", {
  rng <- rm_rng_words(character())
  expect_error(rm_standard_normal(rng), "ran out")
  expect_equal(rm_words_left(rm_rng_words(c("1", "2"))), 2)
})

test_that("a SplitMix64 source repeats for one seed and the version is text", {
  a <- rm_normal(0, 1, rm_rng_splitmix(7))
  b <- rm_normal(0, 1, rm_rng_splitmix(7))
  expect_identical(a, b)
  expect_type(rm_version(), "character")
  expect_equal(rm_u64_to_number("00000000000000ff"), 255)
  expect_length(rm_shuffle(1:5, rm_rng_splitmix(3)), 5L)
})
