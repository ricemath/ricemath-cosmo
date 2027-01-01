# Settings: the record of the C library. R reads the file and the environment; the C parser
# reads the text. Order of the sources, last wins: defaults, the file named by RICEMATH_CONFIG,
# the variables RICEMATH_COSMO_*, the program (settings_set), the argument settings=.
# No folder is searched.

.cfg_prefix <- "RICEMATH_COSMO_"
.cfg_selects <- c("parameters", "halo_reference", "concentration_relation", "multiplicity_function")

.cfg_op <- function(op, s, a = "", b = "", nums = numeric(0), key = "") {
  res <- .Call(C_rm_settings, op, s$block, as.character(a), as.character(b), as.numeric(nums))
  if (res$code != 0L) {
    k <- if (nzchar(res$field)) res$field else key
    if (res$end > res$start && nchar(a) >= res$end) k <- substr(a, res$start + 1, res$end)
    line <- as.integer(res$line)
    msg <- if (line > 0L) sprintf("%s (%s, line %d)", res$reason, k, line) else sprintf("%s (%s)", res$reason, k)
    kind <- .Call(C_rm_kind_name, bitwAnd(res$code, 255L))
    stop(structure(
      class = c("ricemath_config_error", "ricemath_cosmo_error", kind, "error", "condition"),
      list(message = msg, call = NULL, code = res$code, kind_name = kind, key = k,
           reason = res$reason, line = line, start = res$start, end = res$end)
    ))
  }
  res
}

.cfg_new_block <- function() .Call(C_rm_settings_new)

#' The default settings.
#' @export
settings_default <- function() {
  s <- new.env(parent = emptyenv())
  s$block <- .cfg_new_block()
  s$source <- list()
  class(s) <- "ricemath_settings"
  s
}

#' A copy of the settings.
#' @export
settings_copy <- function(s) {
  n <- settings_default()
  n$block <- .Call(C_rm_settings_copy, s$block)
  n$source <- s$source
  n
}

.cfg_keys <- local({
  cache <- NULL
  function() {
    if (is.null(cache)) {
      s <- settings_default()
      n <- as.integer(.Call(C_rm_settings, "info_count", s$block, "", "", numeric(0))$value)
      cache <<- vapply(seq_len(n) - 1L, function(i)
        .Call(C_rm_settings, "info", s$block, "", "", as.numeric(i))$text[[1L]], "")
    }
    cache
  }
})

.cfg_snapshot <- function(s) {
  snap <- list()
  for (k in .cfg_keys()) {
    if (k %in% .cfg_selects) next
    for (suffix in c("", "_sd")) {
      r <- .Call(C_rm_settings, "get", s$block, paste0(k, suffix), "", numeric(0))
      if (r$code == 0L) snap[[paste0(k, suffix)]] <- r$value
    }
  }
  snap[["selects"]] <- .cfg_selects_of(s)
  snap
}

.cfg_selects_of <- function(s) {
  text <- .cfg_op("yaml", s)$text
  found <- list()
  m <- regmatches(text, regexec("(?m)^  halo_reference: (\\S+)", text, perl = TRUE))[[1L]]
  if (length(m)) found$halo_reference <- m[[2L]]
  for (b in c("parameters", "concentration_relation", "multiplicity_function")) {
    m <- regmatches(text, regexec(sprintf("(?m)^  %s:[^\n]*\n    set: (\\S+)", b), text, perl = TRUE))[[1L]]
    if (length(m)) found[[b]] <- m[[2L]]
  }
  found
}

.cfg_mark <- function(s, before, label) {
  after <- .cfg_snapshot(s)
  for (k in setdiff(names(after), "selects")) {
    if (!identical(before[[k]], after[[k]])) s$source[[k]] <- label
  }
  for (k in names(after$selects)) {
    if (!identical(before$selects[[k]], after$selects[[k]])) s$source[[k]] <- label
  }
  invisible(s)
}

.cfg_change <- function(s, label, f) {
  before <- .cfg_snapshot(s)
  r <- f()
  .cfg_mark(s, before, label)
  r
}

#' Read the value of one key.
#' @export
settings_get <- function(s, key) {
  if (key %in% .cfg_selects) {
    return(.cfg_selects_of(s)[[key]])
  }
  .cfg_op("get", s, key, key = key)$value
}

#' Set the value of a key and, when given, its standard deviation.
#' @export
settings_set <- function(s, key, value, std_dev = NULL) {
  .cfg_change(s, "program", function() {
    if (is.null(std_dev)) .cfg_op("set", s, key, nums = value, key = key)
    else .cfg_op("set_sd", s, key, nums = c(value, std_dev), key = key)
  })
  invisible(s)
}

#' Set a set or a choice by its name.
#' @export
settings_set_named <- function(s, key, name) {
  .cfg_change(s, "program", function() .cfg_op("set_named", s, key, name, key = key))
  invisible(s)
}

#' Apply the text of a .yml file; give the number of lines applied.
#' @export
settings_apply_yaml <- function(s, text, source = "program") {
  .cfg_change(s, source, function() as.integer(.cfg_op("apply_yaml", s, text)$value))
}

#' Apply the text of a .env file; give the number of lines applied.
#' @export
settings_apply_env_text <- function(s, text, source = "program") {
  .cfg_change(s, source, function() as.integer(.cfg_op("apply_env_text", s, text)$value))
}

#' Apply one variable; FALSE when the name has not the prefix RICEMATH_COSMO_.
#' @export
settings_apply_env_var <- function(s, name, value, source = "env") {
  .cfg_change(s, source, function() .cfg_op("apply_env_var", s, name, value, key = name)$value != 0)
}

.cfg_read <- function(s, path) {
  text <- paste(readLines(path, warn = FALSE, encoding = "UTF-8"), collapse = "\n")
  text <- paste0(text, "\n")
  label <- paste0("file:", path)
  if (grepl("\\.env$", path) || startsWith(basename(path), ".env")) {
    settings_apply_env_text(s, text, label)
  } else {
    settings_apply_yaml(s, text, label)
  }
  invisible(s)
}

#' Read one .yml file (or .env file when the name ends with .env).
#' @export
settings_from_file <- function(path) {
  s <- settings_default()
  .cfg_read(s, path)
  s
}

#' Read defaults, the RICEMATH_CONFIG file, then the RICEMATH_COSMO_* variables.
#' @export
settings_from_env <- function(environ = as.list(Sys.getenv())) {
  s <- settings_default()
  path <- environ[["RICEMATH_CONFIG"]]
  if (!is.null(path) && nzchar(path)) .cfg_read(s, path)
  for (name in sort(names(environ))) {
    if (startsWith(name, .cfg_prefix) && name != "RICEMATH_COSMO_LIB") {
      settings_apply_env_var(s, name, environ[[name]], "env")
    }
  }
  s
}

#' Make a checked flat cosmology from the settings.
#' @export
settings_cosmology <- function(s) {
  if (!inherits(s, "ricemath_settings")) .type_error("settings must be made with settings_default")
  structure(list(params = .cfg_op("cosmology", s)$text), class = "ricemath_cosmology")
}

#' The settings as .yml text.
#' @export
settings_yaml <- function(s) .cfg_op("yaml", s)$text

#' The 64-bit fingerprint as 16 hexadecimal digits.
#' @export
settings_fingerprint <- function(s) .cfg_op("fingerprint", s)$text

#' Raise an error of class ricemath_config_error when a number is outside its range.
#' @export
settings_validate <- function(s) invisible(.cfg_op("validate", s))

#' For each key: value, standard deviation, unit, citation, locator and source.
#' @export
settings_describe <- function(s) {
  out <- list()
  selects <- .cfg_selects_of(s)
  for (k in .cfg_keys()) {
    if (endsWith(k, "_sd")) next
    info <- .Call(C_rm_settings, "info", s$block, "", "", as.numeric(match(k, .cfg_keys()) - 1L))$text
    if (k %in% .cfg_selects) {
      value <- selects[[k]]; sd <- NA_real_
    } else {
      g <- .Call(C_rm_settings, "get", s$block, k, "", numeric(0))
      value <- if (g$code == 0L) g$value else NA_real_
      g <- .Call(C_rm_settings, "get", s$block, paste0(k, "_sd"), "", numeric(0))
      sd <- if (g$code == 0L) g$value else NA_real_
    }
    src <- s$source[[k]]
    if (is.null(src)) src <- s$source[[paste0(k, "_sd")]]
    out[[k]] <- list(value = value, std_dev = sd, unit = info[[2L]], citation = info[[3L]],
                     locator = info[[4L]], source = if (is.null(src)) "default" else src)
  }
  out
}

#' @export
print.ricemath_settings <- function(x, ...) {
  cat(sprintf("<ricemath_settings fingerprint=%s>\n", settings_fingerprint(x)))
  invisible(x)
}

# --- the settings argument of the functions -------------------------------------------------
.cfg_with <- list(
  comoving_distance = 1L, luminosity_distance = 1L, angular_diameter_distance = 1L,
  distance_modulus = 1L, lookback_time = 1L, age = 1L, proper_kpc_per_arcsec = 1L,
  luminosity_erg_s = 2L, halo_radius_kpc = 2L, halo_mass_msun = 2L,
  halo_concentration = 2L, halo_multiplicity = 2L
)

.cfg_call <- function(fn, s, args) {
  if (!inherits(s, "ricemath_settings")) .type_error("settings must be made with settings_default")
  args <- lapply(args, .num, what = "argument")
  n <- length(args)
  if (n != .cfg_with[[fn]]) .type_error(sprintf("%s with settings= takes %d numbers (the model is in settings)", fn, .cfg_with[[fn]]))
  .cfg_op(fn, s, nums = unlist(args), key = fn)$value
}

.cfg_wrap <- function(fn, old) {
  w <- old
  formals(w) <- c(formals(old), alist(settings = NULL))
  body(w) <- bquote({
    if (is.null(settings)) {
      .(body(old))
    } else {
      mc <- as.list(match.call(expand.dots = FALSE))[-1L]
      mc <- mc[setdiff(names(mc), c("settings", "single"))]
      .cfg_call(.(fn), settings, lapply(mc, eval, envir = parent.frame()))
    }
  })
  environment(w) <- environment(old)
  w
}

for (.n in names(.cfg_with)) assign(.n, .cfg_wrap(.n, get(.n)))
rm(.n)
