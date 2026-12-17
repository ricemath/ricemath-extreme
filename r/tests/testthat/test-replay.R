# Replay of the native call stream (made from the repository fixtures) through the R functions.
# Given a stream row, when the R function is called, then status, field and result bits agree.

repo_root <- function() {
  d <- normalizePath(getwd())
  for (i in 1:6) {
    if (file.exists(file.path(d, "wasm", "src", "lib.rs"))) return(d)
    d <- dirname(d)
  }
  stop("repository root not found")
}

stream_path <- function() {
  p <- Sys.getenv("RICEMATH_EXTREME_RESULTS")
  if (!nzchar(p)) stop("RICEMATH_EXTREME_RESULTS must name the native fixture_results.tsv")
  p
}

native_names <- function() {
  src <- paste(readLines(file.path(repo_root(), "wasm", "src", "lib.rs"), warn = FALSE), collapse = "\n")
  block <- strsplit(strsplit(src, "pub const FUNCTION_NAMES:", fixed = TRUE)[[1]][2], "];", fixed = TRUE)[[1]][1]
  m <- regmatches(block, gregexpr('c"[a-z_0-9]+"', block))[[1]]
  gsub('c"|"', "", m)
}

hex_to_double <- function(text) {
  if (!nzchar(text)) return(numeric(0))
  vapply(strsplit(text, ",", fixed = TRUE)[[1]], function(w) {
    bytes <- as.raw(strtoi(substring(w, seq(1, 15, 2), seq(2, 16, 2)), 16L))
    readBin(rev(bytes), "double", endian = "little")
  }, numeric(1), USE.NAMES = FALSE)
}

double_to_hex <- function(v) {
  paste(vapply(v, function(x) {
    paste(rev(as.character(writeBin(x, raw(), endian = "little"))), collapse = "")
  }, character(1)), collapse = ",")
}

read_stream <- function() {
  lines <- readLines(stream_path(), warn = FALSE)
  end <- grep("^END ", lines)
  expect_length(end, 1L)
  expect_equal(end, length(lines))
  rows <- strsplit(lines[-end], "\t", fixed = TRUE)
  expect_equal(length(rows), as.integer(sub("END ", "", lines[end])))
  rows
}

call_row <- function(fun, row, native) {
  vals <- hex_to_double(row[5])
  f <- get(fun, envir = asNamespace("ricemathextreme"))
  argn <- names(formals(f))
  scal <- setdiff(argn, "data")
  nfixed <- sum(ifelse(scal == "cov", 9L, 1L))
  args <- list()
  off <- 0L
  for (n in scal) {
    if (n == "cov") {
      args[[n]] <- matrix(vals[off + 1:9], 3L, 3L, byrow = TRUE)
      off <- off + 9L
    } else {
      args[[n]] <- vals[off + 1L]
      off <- off + 1L
    }
  }
  if ("data" %in% argn) args[["data"]] <- vals[seq_along(vals) > nfixed]
  do.call(f, args[argn])
}

test_that("every row of the native stream replays with equal bits", {
  native <- native_names()
  expect_equal(length(native), 51L)
  rows <- read_stream()
  bad <- character(0)
  seen <- character(0)
  for (row in rows) {
    fun <- native[as.integer(row[3]) + 1L]
    full <- if (row[2] == "f32") paste0(fun, "_f32") else fun
    seen <- c(seen, full)
    status <- 0L
    field <- "-"
    actual <- ""
    out <- tryCatch(call_row(full, row, native), ricemath_extreme_error = function(e) e)
    if (inherits(out, "ricemath_extreme_error")) {
      status <- out$status
      field <- if (nzchar(out$parameter)) out$parameter else "-"
    } else {
      m <- if (is.matrix(out)) t(out) else out
      actual <- double_to_hex(as.numeric(m))
    }
    got <- c(as.character(status), field, actual)
    want <- c(row[7], row[8], row[6])
    if (!identical(got, want) && length(bad) < 10L) {
      bad <- c(bad, paste(row[4], full, "want", paste(want, collapse = "|"), "got", paste(got, collapse = "|")))
    }
    if (!identical(got, want) && length(bad) >= 10L) break
  }
  expect_equal(bad, character(0))
  expect_setequal(unique(seen), c(native, paste0(native, "_f32")))
})

test_that("the library version is a plain string", {
  expect_match(ricemath_version(), "^[0-9]+\\.[0-9]+")
  expect_equal(length(ricemath_function_names()), 51L)
})
