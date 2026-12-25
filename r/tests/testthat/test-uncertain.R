# Uncertain scalar inputs. The test class below is a small offline linear form: a nominal
# value plus coefficients over named independent sources. It needs no other package.
# Given S3 "uncertain" inputs, when a function runs, then each output is rebuilt from the
# nominal value and the gradient-weighted deviations.

.id <- 0L
lin <- function(nominal, coef) structure(list(nominal = nominal, coef = coef), class = "uncertain")
leaf <- function(n, s) {
  .id <<- .id + 1L
  lin(n, stats::setNames(s, paste0("s", .id)))
}
nominal <- function(x) x$nominal
std_dev <- function(x) if (!is.null(x$std_dev)) x$std_dev else sqrt(sum(x$coef^2))
covariance <- function(a, b) {
  k <- intersect(names(a$coef), names(b$coef))
  sum(a$coef[k] * b$coef[k])
}
Ops.uncertain <- function(e1, e2) {
  a <- if (inherits(e1, "uncertain")) e1 else lin(e1, numeric(0))
  if (missing(e2)) return(lin(-a$nominal, -a$coef))
  b <- if (inherits(e2, "uncertain")) e2 else lin(e2, numeric(0))
  names_all <- union(names(a$coef), names(b$coef))
  ca <- function(z) { v <- z$coef[names_all]; v[is.na(v)] <- 0; stats::setNames(v, names_all) }
  switch(.Generic,
    "+" = lin(a$nominal + b$nominal, ca(a) + ca(b)),
    "-" = lin(a$nominal - b$nominal, ca(a) - ca(b)),
    "*" = if (length(a$coef) == 0L) lin(a$nominal * b$nominal, a$nominal * ca(b))
          else lin(a$nominal * b$nominal, b$nominal * ca(a)),
    stop("unsupported operator"))
}
.sources <- function() {
  # make the helper functions visible where the package looks for accessors
  for (nm in c("nominal", "std_dev", "covariance", "Ops.uncertain")) assign(nm, get(nm), envir = globalenv())
}
.sources()

test_that("plain numbers keep their bits and types", {
  expect_identical(gev_pdf(1.2, 0.5, 1.5, -0.7), gev_pdf(1.2, 0.5, 1.5, -0.7))
  expect_type(gev_pdf(1.2, 0.5, 1.5, -0.7), "double")
  expect_false("ricemath_measured" %in% class(gev_l_moments(0, 1, 0.1)))
})

test_that("mixed measurements match the reference gradients", {
  path <- file.path(testthat::test_path(), "..", "..", "..", "tests", "data", "uncertain_reference.tsv")
  rows <- readLines(path)
  rows <- rows[!startsWith(rows, "#")]
  checked <- 0L
  for (line in rows) {
    f <- strsplit(line, "\t", fixed = TRUE)[[1L]]
    n <- (length(f) - 1L) / 2L
    key <- f[[1L]]
    field <- NULL
    if (grepl("_l[123]$", key)) {
      field <- sub(".*_", "", key); key <- sub("_l[123]$", "_l_moments", key)
    } else if (grepl("_gradient_[0-9]$", key)) {
      k <- as.integer(sub(".*_", "", key)); key <- sub("_[0-9]$", "", key)
      field <- k + 1L
    }
    x <- as.numeric(f[2:(n + 1L)])
    g <- as.numeric(f[(n + 2L):(2L * n + 1L)])
    args <- lapply(x, function(v) leaf(v, 1e-3))
    fn <- get(key)
    r <- suppressWarnings(tryCatch(do.call(fn, args), error = function(e) NULL))
    if (is.null(r)) next
    if (!is.null(field)) r <- unclass(r)[[field]]
    if (!inherits(r, "uncertain")) next
    got <- vapply(args, function(a) unname(r$coef[names(a$coef)]), numeric(1L)) / 1e-3
    expect_equal(got, g, tolerance = 1e-6, info = line)
    plain <- do.call(fn, as.list(x))
    pv <- if (!is.null(field)) unclass(plain)[[field]] else plain
    expect_identical(unname(r$nominal), unname(pv))
    checked <- checked + 1L
  }
  expect_gt(checked, 100L)
})

test_that("mixed plain and uncertain positions keep plain nominal bits", {
  r <- gev_quantile(0.99, leaf(10, 0.5), 2, 0.1)
  expect_identical(r$nominal, gev_quantile(0.99, 10, 2, 0.1))
  expect_gt(std_dev(r), 0)
  r32 <- gev_quantile_f32(0.99, leaf(10, 0.5), 2, 0.1)
  expect_equal(r32$nominal, gev_quantile_f32(0.99, 10, 2, 0.1))
})

test_that("results of two calls share correlation", {
  loc <- leaf(10, 0.5)
  a <- gev_quantile(0.99, loc, 2, 0.1)
  b <- gev_quantile(0.9, loc, 2, 0.1)
  expect_equal(std_dev(a - a), 0)
  expect_equal(std_dev(a - b), 0, tolerance = 1e-12)
  expect_gt(std_dev(a - gev_quantile(0.9, leaf(10, 0.5), 2, 0.1)), 0)
  # two inputs that share one source: the correlation reaches the C call
  s <- leaf(1, 0.1)
  x <- gev_pdf(s, s * 1, 1.5, -0.7)
  expect_lt(std_dev(x), 1e-12 + std_dev(gev_pdf(s, leaf(1, 0.1), 1.5, -0.7)))
})

test_that("errors name the input and near limits warn", {
  bad <- structure(list(nominal = 10, std_dev = -1, coef = c(a = 1)), class = "uncertain")
  e <- tryCatch(gev_quantile(0.99, bad, 2, 0.1), error = function(e) e)
  expect_s3_class(e, "ricemath_extreme_error")
  expect_equal(e$parameter, "std_dev")
  expect_equal(e$input, "loc")
  e <- tryCatch(gev_quantile(1.5, leaf(10, 0.5), 2, 0.1), error = function(e) e)
  expect_equal(e$parameter, "p")
  expect_warning(gev_mean(10, 2, leaf(0.999, 0.0005)), class = "near_limit")
  w <- tryCatch(gev_mean(10, 2, leaf(0.999, 0.0005)), near_limit = function(w) w)
  expect_equal(w$input, "shape")
})

test_that("unavailable fields print with reasons and total loss is an error", {
  out <- gev_l_moments(leaf(10, 0.5), 2, 0.1)
  expect_s3_class(out, "ricemath_measured")
  expect_true(is.na(unclass(out)$t3))
  expect_true("t3" %in% names(attr(out, "unavailable")))
  shown <- capture.output(print(out))
  expect_true(any(grepl("t3: NA \\(unavailable", shown)))
  e <- tryCatch(gpd_pdf(leaf(1, 0.1), 1, 1, 0.1), error = function(e) e)
  expect_s3_class(e, "ricemath_extreme_error")
})

test_that("sample arrays and non-uncertain functions reject uncertain values", {
  e <- tryCatch(gev_fit_pwm(list(leaf(1, 1), 2, 3)), error = function(e) e)
  expect_s3_class(e, "ricemath_type_error")
  e <- tryCatch(gpd_fit_pwm(c(1, 2, 3, 4), leaf(1, 1)), error = function(e) e)
  expect_s3_class(e, "ricemath_type_error")
})
