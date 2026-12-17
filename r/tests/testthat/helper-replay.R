# Replay helpers: read the reference stream of the Rust core (made by the repository generators;
# no expected value is typed here) and call the R function of each row.
#
# Input tags: b = 64-bit bits (hex), n = whole number, f = float, r = random words;
# uppercase tags are length-prefixed lists (O: a count of output items).
# Output tags: b keeps the 64-bit hex text; f and n are compared as binary64 bits.
LAYOUT <- list(
  standard_normal = c("rng:r", "result:f"),
  normal = c("mean:f standard_deviation:f rng:r", "result:f"),
  normal_tail = c("a:f rng:r", "result:f"),
  exponential = c("rate:f rng:r", "result:f"),
  weibull = c("shape:f scale:f rng:r", "result:f"),
  gumbel = c("location:f scale:f rng:r", "result:f"),
  logistic = c("location:f scale:f rng:r", "result:f"),
  cauchy = c("location:f scale:f rng:r", "result:f"),
  pareto = c("shape:f scale:f rng:r", "result:f"),
  gamma = c("shape:f scale:f rng:r", "result:f"),
  beta = c("a:f b:f rng:r", "result:f"),
  chi_squared = c("degrees_of_freedom:f rng:r", "result:f"),
  student_t = c("degrees_of_freedom:f rng:r", "result:f"),
  uniform_fine = c("rng:r", "result:f"),
  uniform_open = c("bits:b", "result:f"),
  bernoulli = c("p:f rng:r", "result:n"),
  geometric = c("p:f rng:r", "result:b"),
  bernoulli_ratio = c("numerator:b denominator:b rng:r", "result:n"),
  uniform_below = c("n:b rng:r", "result:b"),
  shuffle = c("items:B rng:r", "items:b"),
  choose_sorted = c("n:b out:O rng:r", "out:b"),
  reservoir_offer = c("items:B seen:b item:b rng:r", "items:b seen:b"),
  weighted_reservoir_offer = c("items:B keys:F len:n item:b weight:f rng:r", "items:b keys:f len:n"),
  alias_build = c("weights:A", "result:b threshold:b alias:n work:n"),
  alias_sample = c("threshold:B alias:N total:b rng:r", "result:n"),
  stratified = c("out:O rng:r", "out:f"),
  latin_hypercube = c("n:n out:O rng:r", "out:f"),
  alias_weights_from_float = c("weights:D", "result:n scaled:b"),
  alias_build_float = c("weights:D", "result:b scaled:b threshold:b alias:n work:n"),
  poisson = c("mean:f rng:r", "result:b"),
  binomial = c("n:b p:f rng:r", "result:b"),
  hypergeometric = c("population:b successes:b draws:b rng:r", "result:b"),
  multinomial = c("n:b weights:F out:O rng:r", "out:b"),
  dirichlet = c("alpha:F rng:r", "out:f"),
  fisher_f = c("d1:f d2:f rng:r", "result:f"),
  normal_truncated = c("lower:f upper:f rng:r", "result:f"),
  normal_between = c("mean:f std_dev:f lower:f upper:f rng:r", "result:f"),
  cholesky_lower = c("covariance:F n:n", "lower:f"),
  multivariate_normal = c("mean:F lower:F out:O rng:r", "out:f"),
  unit_sphere = c("out:O rng:r", "out:f"),
  unit_ball = c("out:O rng:r", "out:f"),
  latin_hypercube_centered = c("n:n out:O rng:r", "out:f"),
  jittered_grid = c("k:n d:n rng:r", "out:f"),
  reservoir_skip_start = c("k:b rng:r", "result:f"),
  reservoir_skip_next = c("k:b w:f rng:r", "w:f result:b slot:b")
)

hex_double <- function(h) {
  bytes <- as.raw(strtoi(substring(h, seq(1, 15, 2), seq(2, 16, 2)), 16L))
  readBin(rev(bytes), "double", endian = "little")
}

double_hex <- function(x) {
  vapply(x, function(v) paste(rev(as.character(writeBin(v, raw(), endian = "little"))), collapse = ""), "")
}

# One line: R <type> <function> <case> <arguments> <results> <status> <field>.
decode_line <- function(line) {
  p <- strsplit(line, " ", fixed = TRUE)[[1]]
  lst <- function(x) if (x == "-") character() else strsplit(x, ",", fixed = TRUE)[[1]]
  list(
    precision = p[2], name = p[3], case = p[4], args = lst(p[5]), results = lst(p[6]),
    status = as.integer(p[7]), field = if (p[8] == "-") "" else p[8]
  )
}

load_rows <- function(path) {
  lines <- readLines(path)
  m <- regmatches(lines[length(lines)], regexec("^END ([0-9]+)$", lines[length(lines)]))[[1]]
  stopifnot(length(m) == 2L)
  list(rows = lapply(lines[-length(lines)], decode_line), count = as.integer(m[2]))
}

# The R arguments of a row, from the input layout.
row_arguments <- function(row) {
  raw <- row$args
  cursor <- 1L
  out <- list()
  for (token in strsplit(LAYOUT[[row$name]][1], " ", fixed = TRUE)[[1]]) {
    parts <- strsplit(token, ":", fixed = TRUE)[[1]]
    key <- parts[1]
    kind <- parts[2]
    rest <- if (cursor <= length(raw)) raw[cursor:length(raw)] else character()
    if (kind == "r") {
      out$rng <- rm_rng_words(rest)
    } else if (kind == "A") {
      out[[key]] <- rest
    } else if (kind == "D") {
      out[[key]] <- vapply(rest, hex_double, 0, USE.NAMES = FALSE)
    } else if (kind %in% c("B", "F", "N", "O")) {
      count <- as.integer(hex_double(raw[cursor]))
      cursor <- cursor + 1L
      if (kind == "O") {
        out[[key]] <- count
      } else {
        items <- if (count > 0L) raw[cursor:(cursor + count - 1L)] else character()
        cursor <- cursor + count
        out[[key]] <- switch(kind,
          B = items,
          F = vapply(items, hex_double, 0, USE.NAMES = FALSE),
          N = vapply(items, function(h) as.integer(hex_double(h)), 0L, USE.NAMES = FALSE)
        )
      }
    } else {
      v <- raw[cursor]
      cursor <- cursor + 1L
      out[[key]] <- switch(kind, b = v, n = hex_double(v), f = hex_double(v))
    }
  }
  if (row$name == "cholesky_lower" && cursor <= length(raw)) out$lower_len <- hex_double(raw[cursor])
  out
}

result_bits <- function(row, value) {
  tokens <- strsplit(LAYOUT[[row$name]][2], " ", fixed = TRUE)[[1]]
  bits <- character()
  for (token in tokens) {
    parts <- strsplit(token, ":", fixed = TRUE)[[1]]
    item <- if (length(tokens) == 1L) value else value[[parts[1]]]
    bits <- c(bits, if (parts[2] == "b") item else double_hex(as.double(item)))
  }
  bits
}

# Replays one row; returns NULL when status, bits and detail field agree, else a message.
replay_row <- function(row) {
  fn <- get(paste0("rm_", row$name), envir = asNamespace("ricemathsampling"))
  args <- row_arguments(row)
  if (row$precision == "f32") args$single <- TRUE
  got <- tryCatch(
    {
      value <- do.call(fn, args)
      list(0L, paste(result_bits(row, value), collapse = ","), "")
    },
    ricemath_error = function(e) list(e$status, "", e$field)
  )
  want <- list(row$status, paste(row$results, collapse = ","), row$field)
  if (identical(got, want)) return(NULL)
  sprintf("%s %s %s: got (%s); expected (%s)", row$precision, row$name, row$case,
          paste(unlist(got), collapse = " "), paste(unlist(want), collapse = " "))
}
