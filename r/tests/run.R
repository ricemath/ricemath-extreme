# Run the tests of the package that is installed in the library path.
library(testthat)
library(ricemathextreme)
res <- test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = FALSE)
df <- as.data.frame(res)
if (any(df$failed > 0) || any(df$error)) quit(status = 1L)
