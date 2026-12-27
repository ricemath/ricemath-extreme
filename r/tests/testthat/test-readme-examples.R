# Runs the examples of r/README.md in order in one new environment.
# Given the README page, when its examples run, then none stops with an error.
# An example is an R block that is followed by a text block with its output.
# Install commands (sh blocks) and blocks that only show a call are left out.

readme_path <- function() {
  cands <- c(file.path(testthat::test_path(), "..", "..", "README.md"), "r/README.md")
  for (p in cands) if (file.exists(p)) return(normalizePath(p))
  NA_character_
}

read_blocks <- function(path) {
  lines <- readLines(path, warn = FALSE)
  fences <- grep("^```", lines)
  blocks <- list()
  for (i in seq(1, length(fences) - 1, by = 2)) {
    open <- fences[i]
    close <- fences[i + 1]
    blocks[[length(blocks) + 1]] <- list(
      lang = sub("^```", "", lines[open]),
      code = if (close > open + 1) lines[(open + 1):(close - 1)] else character(0)
    )
  }
  blocks
}

test_that("the README page is present", {
  expect_false(is.na(readme_path()))
})

test_that("the examples of the README page run in order without error", {
  skip_if(is.na(readme_path()), "README page missing")
  blocks <- read_blocks(readme_path())
  is_example <- vapply(seq_along(blocks), function(i) {
    blocks[[i]]$lang == "r" && i < length(blocks) && blocks[[i + 1]]$lang == "text"
  }, logical(1))
  examples <- blocks[is_example]
  expect_gt(length(examples), 0)
  env <- new.env()
  for (k in seq_along(examples)) {
    msg <- tryCatch({
      eval(parse(text = examples[[k]]$code), envir = env)
      NULL
    }, error = function(e) conditionMessage(e))
    expect_null(msg, info = paste("example", k))
  }
})
