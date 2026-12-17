# Given input that the C library rejects, when a function is called,
# then the caller gets an R error with the status, and the process goes on.

test_that("a rejected scale gives a classed error and not a stop of the process", {
  e <- tryCatch(gev_pdf(1, 0, -1, 0.1), error = function(e) e)
  expect_s3_class(e, "ricemath_extreme_error")
  expect_gt(e$status, 0L)
  expect_equal(e$kind, "invalid_input")
  expect_equal(e$parameter, "scale")
  expect_equal(gev_cdf(1, 0, 1, 0), exp(-exp(-1)))
})

test_that("an empty sample is an error", {
  expect_error(gev_fit_pwm(numeric(0)), class = "ricemath_extreme_error")
  expect_error(gev_fit_pwm_f32(numeric(0)), class = "ricemath_extreme_error")
})

test_that("a bad covariance matrix and a bad count are errors", {
  expect_error(gev_return_level_variance(100, 0, 1, 0.1, diag(2)), "3 by 3")
  expect_error(hill_estimator(c(1, 2, 3), -1), "whole number")
  expect_error(hill_estimator(c(1, 2, 3), 1.5), "whole number")
  expect_error(gev_pdf("a", 0, 1, 0.1), "one number")
  expect_error(gev_pdf(1, 0, 1), "argument")
})

test_that("not a number inputs are rejected by the library", {
  expect_error(gev_quantile(NaN, 0, 1, 0.1), class = "ricemath_extreme_error")
  expect_error(gev_fit_pwm(c(1, NaN, 3)), class = "ricemath_extreme_error")
})

test_that("results have the documented shape", {
  # The PWM fit needs the data in ascending order.
  fit <- gev_fit_pwm(sort(c(3, 5, 4, 8, 6, 7, 5.5, 9, 4.5, 6.5)))
  expect_named(fit, c("loc", "scale", "shape"))
  m <- gev_observed_information(c(3, 5, 4, 8, 6, 7, 5.5, 9, 4.5, 6.5), 5, 2, 0.1)
  expect_equal(dim(m), c(3L, 3L))
  expect_named(gev_sample <- sample_l_moments(c(1, 2, 3, 4, 10)), c("l1", "l2", "l3", "t3"))
})
