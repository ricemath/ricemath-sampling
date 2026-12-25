test_that("the mean of cos matches the reference table of von Mises means", {
  path <- file.path(Sys.getenv("RICEMATH_SAMPLING_REPO", unset = "."), "tests", "fixtures", "von_mises.tsv")
  if (!file.exists(path)) path <- file.path("..", "..", "..", "tests", "fixtures", "von_mises.tsv")
  lines <- grep("^von_mises\t", readLines(path), value = TRUE)
  rows <- do.call(rbind, lapply(strsplit(lines, "\t"), function(f) c(as.numeric(f[2]), as.numeric(f[3]))))
  rows <- rows[rows[, 1] >= 0.3 & rows[, 1] <= 20, , drop = FALSE]
  expect_equal(nrow(rows), 5)
  n <- 5000
  for (i in seq_len(nrow(rows))) {
    for (single in c(FALSE, TRUE)) {
      rng <- rm_rng_splitmix(7)
      x <- vapply(seq_len(n), function(j) rm_von_mises(0.7, rows[i, 1], rng, single = single), numeric(1))
      expect_true(all(x > -pi - 1e-6 & x <= pi + 1e-6))
      cs <- cos(x - 0.7)
      tolerance <- 5 * sd(cs) / sqrt(n) + if (single) 1e-4 else 0
      expect_lte(abs(mean(cs) - rows[i, 2]), tolerance)
    }
  }
})

test_that("a negative concentration gives an R error and the process goes on", {
  rng <- rm_rng_splitmix(1)
  e <- tryCatch(rm_von_mises(0, -1, rng), error = function(e) e)
  expect_s3_class(e, "ricemath_error")
  expect_gt(e$status, 0L)
  expect_true(is.numeric(rm_von_mises(0, 1, rng)))
})
