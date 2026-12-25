# Uncertain scalar inputs: objects of the S3 class "uncertain" (no package import).
# The class is found by its name; the nominal value and deviation come from the
# accessors `nominal()` and `std_dev()` when they exist, else from the attribute or element
# of the same name. Each output is built with the caller's own arithmetic as the nominal
# value plus the sum of gradient-weighted deviations. Nothing here runs for plain numbers.

.rm_prop_names <- c(
  "gev_pdf", "gev_ln_pdf", "gev_cdf", "gev_sf", "gev_quantile",
  "gpd_pdf", "gpd_ln_pdf", "gpd_cdf", "gpd_sf", "gpd_quantile",
  "gev_mean", "gev_variance", "gpd_mean", "gpd_variance",
  "gev_l_kurtosis", "gpd_l_kurtosis", "gev_return_level", "gpd_return_level",
  "gev_return_period", "gpd_return_period", "gpd_mean_excess",
  "gev_l_moments", "gpd_l_moments",
  "gev_return_level_gradient", "gpd_return_level_gradient"
)

.rm_type_error <- function(msg) {
  stop(structure(class = c("ricemath_type_error", "error", "condition"),
                 list(message = msg, call = NULL)))
}

.rm_accessor <- function(x, what) {
  f <- get0(what, envir = globalenv(), mode = "function", inherits = TRUE)
  v <- if (is.null(f)) NULL else tryCatch(f(x), error = function(e) NULL)
  if (is.null(v)) v <- attr(x, what, exact = TRUE)
  if (is.null(v) && is.list(x)) v <- x[[what]]
  if (is.null(v) || !is.numeric(v) || length(v) != 1L) {
    .rm_type_error(sprintf("an uncertain value needs a numeric `%s`", what))
  }
  as.double(v)
}

.rm_correlation <- function(items) {
  n <- length(items)
  m <- diag(1, n)
  linked <- FALSE
  f <- get0("covariance", envir = globalenv(), mode = "function", inherits = TRUE)
  if (is.null(f)) return(NULL)
  for (i in seq_len(n)) for (j in seq_len(n)) {
    a <- items[[i]]
    b <- items[[j]]
    if (i == j || is.null(a$obj) || is.null(b$obj) || a$sd <= 0 || b$sd <= 0) next
    cv <- tryCatch(f(a$obj, b$obj), error = function(e) NULL)
    if (is.numeric(cv) && length(cv) == 1L && is.finite(cv)) {
      m[i, j] <- cv / (a$sd * b$sd)
      linked <- TRUE
    }
  }
  if (linked) as.double(t(m)) else NULL
}

.rm_uncertain <- function(frame, formal, name, width, form, names) {
  base <- sub("_f32$", "", name)
  if (!(base %in% .rm_prop_names)) {
    .rm_type_error(sprintf("%s: uncertain values are not accepted by this function", name))
  }
  items <- lapply(formal, function(key) {
    x <- get(key, envir = frame, inherits = FALSE)
    if (inherits(x, "uncertain")) {
      list(key = key, obj = x, nom = .rm_accessor(x, "nominal"), sd = .rm_accessor(x, "std_dev"))
    } else {
      list(key = key, obj = NULL, nom = .rm_scalar(x, key), sd = 0)
    }
  })
  nom <- vapply(items, function(i) i$nom, numeric(1L))
  sds <- vapply(items, function(i) i$sd, numeric(1L))
  res <- .Call(rm_propagate, base, as.integer(width), nom, sds, .rm_correlation(items))
  if (res[[1L]] != 0L) {
    pos <- bitwShiftR(res[[1L]], 8L) - 1L
    input <- if (pos >= 0L && pos < length(formal)) formal[[pos + 1L]] else NA_character_
    param <- res[[2L]]
    reason <- res[[3L]]
    where <- if (identical(param, "std_dev") && !is.na(input)) sprintf("std_dev of `%s`", input) else param
    msg <- sprintf("%s: %s: %s", name, where, if (nzchar(reason)) reason else res[[4L]])
    stop(structure(
      class = c("ricemath_extreme_error", "error", "condition"),
      list(message = msg, call = NULL, status = res[[1L]], kind = res[[4L]],
           parameter = param, reason = reason, input = input)
    ))
  }
  fields <- if (form == "scalar") "value" else if (base %in% c("gev_l_moments", "gpd_l_moments")) c("l1", "l2", "l3") else names
  count <- length(items)
  built <- list()
  unavailable <- character(0)
  for (k in seq_along(fields)) {
    note <- res[[7L]][[k]]
    kind <- bitwAnd(note, 255L)
    if (kind == 2L) {
      built[[fields[[k]]]] <- NA_real_
      unavailable[[fields[[k]]]] <- res[[9L]][[k]]
      next
    }
    if (kind == 1L) {
      pos <- bitwShiftR(note, 8L) - 1L
      input <- if (pos >= 0L && pos < count) formal[[pos + 1L]] else "input"
      warning(structure(
        class = c("near_limit", "ricemath_near_limit", "warning", "condition"),
        list(message = sprintf("%s: %s is near a limit of input %s", name, fields[[k]], input),
             call = NULL, input = input, field = fields[[k]])
      ))
    }
    total <- NULL
    for (j in seq_len(count)) {
      obj <- items[[j]]$obj
      if (is.null(obj)) next
      term <- res[[8L]][[(k - 1L) * count + j]] * (obj - items[[j]]$nom)
      total <- if (is.null(total)) term else total + term
    }
    built[[fields[[k]]]] <- res[[5L]][[k]] + total
  }
  if (form == "scalar") return(built[[1L]])
  for (key in names) {
    if (!(key %in% fields)) {
      built[[key]] <- NA_real_
      unavailable[[key]] <- "no propagated output for this field"
    }
  }
  structure(built[names], class = "ricemath_measured", unavailable = unavailable)
}

#' Print a result with several uncertain fields.
#' @param x A result of `ricemath_measured` class.
#' @param ... Not used.
#' @return `x`, invisibly.
#' @export
print.ricemath_measured <- function(x, ...) {
  why <- attr(x, "unavailable")
  for (key in names(x)) {
    if (key %in% names(why)) {
      cat(key, ": NA (unavailable: ", why[[key]], ")\n", sep = "")
    } else {
      cat(key, ": ", sep = "")
      print(unclass(x)[[key]])
    }
  }
  invisible(x)
}
