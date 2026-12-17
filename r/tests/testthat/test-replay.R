# Replays the f64 cases of the repository's test fixtures (the results file of
# the Rust core) through the R functions and compares status, bits and field.

hex_to_double <- function(h) {
  if (!nzchar(h) || h == "-") return(numeric(0))
  parts <- strsplit(h, ",", fixed = TRUE)[[1]]
  bytes <- unlist(lapply(parts, function(p) strtoi(substring(p, seq(1, 15, 2), seq(2, 16, 2)), 16L)))
  readBin(as.raw(bytes), "double", n = length(parts), endian = "big")
}

bits <- function(v) writeBin(as.double(v), raw(), endian = "big")

ENDS <- c("not_a_knot", "natural", "clamped", "second_derivative")

run_row <- function(name, rule, a) {
  take <- function(k) { k <- min(k, length(a)); out <- a[seq_len(k)]; a <<- a[seq_len(length(a)) > k]; out }
  ext <- if (rule == 1) "end_piece" else "error"
  if (name == "find_interval") {
    t <- take(1)
    return(as.numeric(find_interval(a, t)))
  }
  if (grepl("^bi", name)) {
    p <- if (name == "bicubic_slopes") numeric(0) else take(2)
    nxy <- take(2)
    x <- take(nxy[1]); y <- take(nxy[2])
    zv <- take(min(nxy[1] * nxy[2], length(a)))
    z <- if (length(zv) == nxy[1] * nxy[2]) matrix(zv, nrow = nxy[1], ncol = nxy[2], byrow = TRUE) else zv
    if (name == "bicubic_slopes") return(bicubic_slopes(x, y, z))
    if (name == "bilinear") return(bilinear(x, y, z, p[1], p[2], ext))
    return(bicubic(x, y, z, a, p[1], p[2], ext))
  }
  end <- if (name == "cubic_spline_slopes") take(2) else NULL
  n <- take(1)
  x <- take(n); y <- take(n)
  switch(name,
    cubic_spline_slopes = cubic_spline_slopes(x, y, ENDS[rule + 1], end[1], end[2]),
    periodic_spline_slopes = periodic_spline_slopes(x, y),
    pchip_slopes = pchip_slopes(x, y),
    akima_slopes = akima_slopes(x, y),
    makima_slopes = makima_slopes(x, y))
}

test_that("every f64 slope, find_interval and grid case of the fixtures agrees", {
  path <- Sys.getenv("RICEMATH_INTERP_RESULTS")
  if (!nzchar(path)) skip("RICEMATH_INTERP_RESULTS is not set (run through tools/gate.sh)")
  lines <- readLines(path)
  expect_true(grepl("^END [0-9]+$", lines[length(lines)]))
  rows <- strsplit(lines[-length(lines)], "\t", fixed = TRUE)
  known <- c("find_interval", "cubic_spline_slopes", "periodic_spline_slopes", "pchip_slopes",
             "akima_slopes", "makima_slopes", "bilinear", "bicubic_slopes", "bicubic")
  replayed <- 0L
  bad <- character(0)
  for (r in rows) {
    if (r[2] != "f64" || !(r[5] %in% known) || r[8] == "100") next
    a <- hex_to_double(r[7])
    want <- hex_to_double(r[9])
    status <- 0L
    field <- "-"
    got <- tryCatch(run_row(r[5], as.integer(r[6]), a), ricemath_interp_error = function(e) {
      status <<- e$kind
      field <<- if (nzchar(e$field)) e$field else "-"
      numeric(0)
    })
    if (status == 0L && r[5] %in% c("bilinear", "bicubic")) want <- want[1]
    ok <- status == as.integer(r[8]) && identical(bits(got), bits(want)) &&
      (status == 0L || field == r[10])
    replayed <- replayed + 1L
    if (!ok) bad <- c(bad, paste(r[3], r[4], r[5], "status", status, r[8]))
  }
  expect_gt(replayed, 1000L)
  expect_equal(head(bad, 10), character(0))
})
