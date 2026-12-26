# Scenarios of tests/features/cosmo_r.feature. The offline class "uncertain" below is linear:
# a nominal value plus coefficients on independent sources, with the operators of the caller.
uc_id <- 0L
uc <- function(x, sd) {
  uc_id <<- uc_id + 1L
  id <- paste0("s", uc_id)
  structure(list(nominal = x, src = setNames(sd, id), d = setNames(1, id)), class = "uncertain")
}
uc_parts <- function(x) {
  if (inherits(x, "uncertain")) x else list(nominal = x, src = numeric(0), d = numeric(0))
}
uc_ops <- function(e1, e2) {
  a <- uc_parts(e1)
  b <- uc_parts(e2)
  src <- c(a$src, b$src)
  src <- src[!duplicated(names(src))]
  full <- function(p) {
    v <- setNames(numeric(length(src)), names(src))
    v[names(p$d)] <- p$d
    v
  }
  d <- switch(.Generic,
    "+" = full(a) + full(b),
    "-" = full(a) - full(b),
    "*" = full(a) * b$nominal + full(b) * a$nominal
  )
  nom <- get(.Generic)(a$nominal, b$nominal)
  structure(list(nominal = nom, src = src, d = d), class = "uncertain")
}
uc_sd <- function(x) sqrt(sum((x$d * x$src[names(x$d)])^2))
uc_cov <- function(x, y) {
  ids <- intersect(names(x$d), names(y$d))
  sum(x$d[ids] * y$d[ids] * x$src[ids]^2)
}
ns <- asNamespace("ricemathcosmo")
registerS3method("Ops", "uncertain", uc_ops, envir = baseenv())
registerS3method("nominal", "uncertain", function(x) x$nominal, envir = ns)
registerS3method("std_dev", "uncertain", uc_sd, envir = ns)
registerS3method("covariance", "uncertain", uc_cov, envir = ns)

m <- cosmology_flat(67.5, 0.31, t_cmb0 = 2.725, n_eff = 3.046)
fd <- function(f, x, h = 1e-6) (f(x + h) - f(x - h)) / (2 * h)

test_that("Plain R compatibility", {
  expect_identical(age(m, 1), cosmo_call("age", m$params, 1)$values)
  expect_type(age(m, c(0, 1)), "double")
  expect_identical(names(formals(age)), c("cosmo", "z", "single", "settings"))
  expect_identical(names(formals(sound_horizon)), c("cosmo", "ob0", "z", "single"))
  expect_error(age(m, -1), class = "invalid_input")
  expect_null(utils::packageDescription("ricemathcosmo")$Imports)
})

test_that("R measured arguments", {
  z <- uc(1, 0.01)
  got <- comoving_distance(m, z)
  expect_identical(nominal(got), comoving_distance(m, 1))
  expect_equal(std_dev(got), abs(fd(function(x) comoving_distance(m, x), 1)) * 0.01, tolerance = 1e-6)
  mixed <- comoving_distance_between(m, uc(0.2, 0.01), 0.9)
  expect_identical(nominal(mixed), comoving_distance_between(m, 0.2, 0.9))
  expect_gt(std_dev(mixed), 0)
  both <- sound_horizon(m, uc(0.045, 0.001), uc(1000, 1))
  expect_identical(nominal(both), sound_horizon(m, 0.045, 1000))
  every <- transfer_eh98(uc(0.1, 0.001), uc(0.31, 0.003), uc(0.05, 0.001), uc(0.675, 0.005), uc(2.725, 0.001))
  expect_identical(nominal(every), transfer_eh98(0.1, 0.31, 0.05, 0.675, 2.725))
  expect_gt(std_dev(every), 0)
  expect_equal(std_dev(age(m, uc(1, 0))), 0)
  expect_equal(std_dev(recombination_redshift_hs96(uc(0.0224, 0), uc(0.14, 0))), 0)
})

test_that("R measured arguments match tests/data/uncertain_reference.tsv", {
  path <- Sys.getenv("RICEMATH_UNCERTAIN_REFERENCE")
  skip_if(path == "", "RICEMATH_UNCERTAIN_REFERENCE is not set")
  rows <- strsplit(grep("^[^#]", readLines(path), value = TRUE), "\t")
  seen <- 0L
  for (r in rows) {
    if (length(r) != 28L || !(r[[3]] %in% getNamespaceExports("ricemathcosmo"))) next
    f <- get(r[[3]], envir = ns)
    if (!identical(names(formals(f)), c("cosmo", "z", "single", "settings"))) next
    v <- as.numeric(r[4:11])
    de <- if (r[[2]] == "lambda") "lambda" else "w0wa"
    model <- if (r[[1]] == "1") {
      cosmology_flat(v[[1]], v[[2]], de, v[[6]], v[[7]], v[[4]], v[[5]])
    } else {
      cosmology_curved(v[[1]], v[[2]], v[[3]], de, v[[6]], v[[7]], v[[4]], v[[5]])
    }
    sd <- as.numeric(r[[19]])
    slope <- as.numeric(r[[27]])
    got <- suppressWarnings(f(model, uc(v[[8]], sd)))
    expect_equal(std_dev(got), abs(slope * sd), tolerance = 1e-9, info = r[[3]])
    seen <- seen + 1L
  }
  expect_gt(seen, 10L)
})

test_that("R shared uncertainty", {
  x <- uc(0.5, 0.02)
  expect_equal(std_dev(comoving_distance(m, x) - comoving_distance(m, x)), 0)
  both <- luminosity_distance(m, x) - comoving_distance(m, x)
  slope <- fd(function(z) luminosity_distance(m, z) - comoving_distance(m, z), 0.5)
  expect_equal(std_dev(both), abs(slope) * 0.02, tolerance = 1e-6)
  tied <- comoving_distance_between(m, x * 0.4, x * 1.8)
  wide <- comoving_distance_between(m, uc(0.2, 0.01), uc(0.9, 0.01))
  expect_false(isTRUE(all.equal(std_dev(tied) / 0.02, std_dev(wide) / 0.01)))
  slope <- fd(function(t) comoving_distance_between(m, 0.4 * t, 1.8 * t), 0.5)
  expect_equal(std_dev(tied), abs(slope) * 0.02, tolerance = 1e-5)
  y <- x * 1
  expect_equal(std_dev(comoving_distance_between(m, x * 0.4, y * 1.8)), std_dev(tied), tolerance = 1e-9)
})

test_that("R near limit", {
  w <- tryCatch(comoving_distance(m, uc(0.001, 0.01)), warning = function(w) w)
  expect_s3_class(w, "near_limit")
  expect_equal(w$input, "z")
  got <- suppressWarnings(comoving_distance(m, uc(0.001, 0.01)))
  expect_gt(std_dev(got), 0)
  expect_no_warning(comoving_distance(m, uc(0.5, 0.01)))
})

test_that("R rejected inputs", {
  bad <- structure(list(nominal = 0.5, std_dev = -1), class = "bad_uncertain")
  e <- tryCatch(comoving_distance(m, bad), error = function(e) e)
  expect_s3_class(e, "ricemath_cosmo_error")
  expect_equal(e$field, "std_dev")
  e <- tryCatch(comoving_distance(m, uc(-1, 0.1)), error = function(e) e)
  expect_s3_class(e, "invalid_input")
  expect_equal(e$field, "z")
  expect_error(comoving_distance(m, list(uc(0.5, 0.1))), "array", class = "ricemath_type_error")
  expect_error(comoving_distance(m, c(0.5, 1)) + 0, NA)
  expect_error(comoving_distance_between(m, uc(0.2, 0.01), c(0.5, 1)), "scalar", class = "ricemath_type_error")
  wild <- uc(0.2, 0.01)
  registerS3method("covariance", "uncertain", function(x, y) 9 * 0.01 * 0.01, envir = ns)
  on.exit(registerS3method("covariance", "uncertain", uc_cov, envir = ns))
  e <- tryCatch(comoving_distance_between(m, wild, uc(0.9, 0.01)), error = function(e) e)
  expect_s3_class(e, "ricemath_cosmo_error")
  expect_equal(e$field, "corr")
})

test_that("R output availability", {
  local_mocked_bindings(.package = "ricemathcosmo", .cprop = function(...) {
    list(code = 0L, value = NaN, std_dev = NaN, note = 2L, grad = 0, field = "", reason = "")
  })
  e <- tryCatch(comoving_distance(m, uc(0.5, 0.01)), error = function(e) e)
  expect_s3_class(e, "ricemath_cosmo_error")
  expect_s3_class(e, "unavailable")
})

test_that("R usage page", {
  path <- testthat::test_path("..", "..", "README.md")
  skip_if(!file.exists(path), "README.md is not beside the tests")
  text <- paste(readLines(path), collapse = "\n")
  at <- regexpr("\n#+ [^\n]*[Uu]ncertain", text)
  expect_gt(at, 0)
  expect_false(grepl("uncertain", tolower(substr(text, 1, at))))
  expect_lt(regexpr("```r", text), at)
  later <- tolower(substr(text, at, nchar(text)))
  expect_true(grepl("plain calls do not change", later))
})

test_that("every scoped function takes an uncertain argument", {
  path <- Sys.getenv("RICEMATH_UNCERTAIN_REFERENCE")
  skip_if(path == "", "RICEMATH_UNCERTAIN_REFERENCE is not set")
  rows <- strsplit(grep("^[^#]", readLines(path), value = TRUE), "\t")
  scoped <- unique(vapply(rows, function(r) r[[3]], ""))
  expect_true(all(scoped %in% getNamespaceExports("ricemathcosmo")))
})
