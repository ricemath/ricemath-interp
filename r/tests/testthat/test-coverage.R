# Coverage: every function of the C header (without the prefix and the _f32 forms) is in the R package,
# or has a reason in `not_in_r`.
test_that("each C function is in the R package", {
  header <- Sys.getenv("RICEMATH_INTERP_HEADER", file.path("..", "..", "..", "capi", "include", "ricemath_interp.h"))
  if (!file.exists(header)) skip("the C header is not here")
  txt <- paste(readLines(header), collapse = "\n")
  names <- unique(sub("^rm_interp_", "", regmatches(txt, gregexpr("rm_interp_[a-z0-9_]+(?=\\()", txt, perl = TRUE))[[1]]))
  names <- names[!grepl("_f32$", names)]
  # reasons: helper or type-related functions that R does not need
  not_in_r <- c(
    version = "interp_version", status_name = "the R error holds the name", error_kind = "the R error holds the kind", error_kind_name = "the R error holds the name",
    aaa_work_len = "length helper; R allocates", tricubic_slopes_len = "length helper; R allocates",
    rbf_tail_len = "length helper; R allocates", rbf_coef_len = "length helper; R allocates",
    rbf_work_len = "length helper; R allocates", bspline_work_len = "length helper; R allocates",
    smoothing_spline_work_len = "length helper; R allocates", check_grid = "check_grid", check_values = "check_values",
    find_interval = "find_interval")
  have <- getNamespaceExports("ricemathinterp")
  # The number forms of this language come with their own task.
  bases <- sub("_(ratio|i64)$", "", names)
  # These validation helpers have no public R call; their integer forms do not either.
  for (name in c("check_grid", "check_values", "find_interval")) {
    not_in_r[paste0(name, "_ratio")] <- "the forms of this language come with its own task"
    not_in_r[paste0(name, "_i64")] <- "the forms of this language come with its own task"
  }
  names <- names[!(bases != names & bases %in% have)]
  missing <- setdiff(names[!(names %in% have)], names(not_in_r))
  expect_equal(missing, character(0))
  expect_true("aaa_fit" %in% names && !("aaa_fit" %in% names(not_in_r)))
})
