# Plain helpers shared by all functions of the package.

.rm_scalar <- function(x, name) {
  if (!is.numeric(x) || length(x) != 1L) {
    stop(sprintf("`%s` must be one number", name), call. = FALSE)
  }
  as.double(x)
}

.rm_data <- function(x) {
  if (is.list(x) || inherits(x, "uncertain")) {
    if (inherits(x, "uncertain") || any(vapply(x, inherits, logical(1L), what = "uncertain"))) {
      stop(structure(class = c("ricemath_type_error", "error", "condition"),
        list(message = "uncertain values are not accepted in a sample array", call = NULL)))
    }
  }
  if (!is.numeric(x)) stop("`data` must be a numeric vector", call. = FALSE)
  as.double(x)
}

.rm_cov <- function(x) {
  if (!is.numeric(x) || !identical(dim(x), c(3L, 3L))) {
    stop("`cov` must be a numeric 3 by 3 matrix", call. = FALSE)
  }
  as.double(t(x))
}

.rm_run <- function(id, width, name, args, form, names) {
  frame <- parent.frame()
  for (key in ls(frame, all.names = FALSE)) {
    if (is.object(get0(key, envir = frame, inherits = FALSE)) &&
        inherits(get(key, envir = frame, inherits = FALSE), "uncertain")) {
      return(.rm_uncertain(frame, names(formals(sys.function(sys.parent()))), name, width, form, names))
    }
  }
  res <- .Call(rm_call, id, width, args)
  if (res[[1L]] != 0L) {
    kind <- res[[4L]]
    reason <- res[[3L]]
    msg <- sprintf("%s: %s", name, if (nzchar(reason)) reason else kind)
    cond <- structure(
      class = c("ricemath_extreme_error", "error", "condition"),
      list(message = msg, call = NULL, status = res[[1L]], kind = kind,
           parameter = res[[2L]], reason = reason)
    )
    stop(cond)
  }
  v <- res[[5L]]
  if (form == "scalar") return(v)
  if (startsWith(form, "matrix")) {
    n <- as.integer(substring(form, 7L))
    return(matrix(v, n, n, byrow = TRUE))
  }
  if (!is.null(names)) names(v) <- names
  v
}

#' The version of the C library in use.
#' @return A character string.
#' @export
ricemath_version <- function() .Call(rm_version)

#' The names of the functions that the C library offers.
#' @return A character vector.
#' @export
ricemath_function_names <- function() .Call(rm_names)
