results_path <- Sys.getenv("RICEMATH_SAMPLING_RESULTS")

test_that("every line of the reference stream replays with equal status, bits and field", {
  skip_if(results_path == "", "RICEMATH_SAMPLING_RESULTS is not set")
  stream <- load_rows(results_path)
  expect_equal(length(stream$rows), stream$count)
  names_seen <- unique(vapply(stream$rows, function(r) r$name, ""))
  expect_setequal(names_seen, names(LAYOUT))
  differences <- Filter(Negate(is.null), lapply(stream$rows, replay_row))
  if (length(differences)) message(paste(head(differences, 10), collapse = "\n"))
  expect_length(differences, 0L)
})

test_that("a changed expectation is found", {
  skip_if(results_path == "", "RICEMATH_SAMPLING_RESULTS is not set")
  rows <- load_rows(results_path)$rows
  ok <- Filter(function(r) r$status == 0L && length(r$results) > 0L && r$name != "shuffle", rows)[[1]]
  expect_null(replay_row(ok))
  ok$results[1] <- double_hex(hex_double(ok$results[1]) + 1)
  expect_false(is.null(replay_row(ok)))
  bad <- Filter(function(r) r$status != 0L && nzchar(r$field), rows)[[1]]
  expect_null(replay_row(bad))
  bad$field <- paste0(bad$field, "_changed")
  expect_false(is.null(replay_row(bad)))
})
