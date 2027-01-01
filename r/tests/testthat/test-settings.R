# Given the settings record, test the config cases, the order of the sources and settings=.
YAML <- paste0("cosmo:\n  parameters: planck2018_ttteee_lowe_lensing_bao\n",
               "  parameters.h0: 70\n  parameters.h0_sd: 1.2\n",
               "  include_radiation: 0\n  halo_reference: 'mean'\n")

test_that("default settings carry the cited defaults", {
  s <- settings_default()
  expect_equal(c(settings_get(s, "parameters.h0"), settings_get(s, "parameters.h0_sd"),
                 settings_get(s, "w0"), settings_get(s, "halo_overdensity")),
               c(67.36, 0.54, -1, 200))
  expect_equal(settings_get(s, "parameters"), "planck2018_ttteee_lowe_lensing")
  settings_validate(s)
  expect_equal(settings_describe(s)[["parameters.h0"]]$source, "default")
})

test_that("yaml forms, error line and key, and a failed apply changes nothing", {
  s <- settings_default()
  expect_equal(settings_apply_yaml(s, YAML), 5L)
  expect_equal(c(settings_get(s, "parameters.h0"), settings_get(s, "parameters.h0_sd"),
                 settings_get(s, "parameters.om0")), c(70, 1.2, 0.3111))
  expect_equal(settings_get(s, "halo_reference"), "mean")
  expect_equal(settings_describe(s)[["parameters.h0"]]$source, "program")
  before <- settings_fingerprint(s)
  text <- "cosmo:\n  halo_overdensti: 5\n"
  e <- tryCatch(settings_apply_yaml(s, text), error = function(e) e)
  expect_s3_class(e, "ricemath_config_error")
  expect_s3_class(e, "ricemath_cosmo_error")
  expect_equal(e$line, 2L)
  expect_equal(substr(text, e$start + 1, e$end), "halo_overdensti")
  expect_equal(e$key, "halo_overdensti")
  expect_match(conditionMessage(e), "line 2")
  expect_equal(settings_fingerprint(s), before)
  t2 <- settings_default()
  settings_apply_yaml(t2, settings_yaml(s))
  expect_equal(settings_fingerprint(t2), settings_fingerprint(s))
  expect_equal(settings_apply_yaml(settings_default(), "a: 1\n"), 0L)
  expect_equal(settings_apply_yaml(settings_default(), ""), 0L)
})

test_that("env text, variable, file and set_named", {
  s <- settings_default()
  expect_equal(settings_apply_env_text(s, "RICEMATH_COSMO_W0=-0.9\nOTHER=1\n"), 1L)
  expect_equal(settings_get(s, "w0"), -0.9)
  expect_false(settings_apply_env_var(s, "HOME", "x"))
  expect_true(settings_apply_env_var(s, "RICEMATH_COSMO_HALO_OVERDENSITY", "500"))
  expect_equal(settings_get(s, "halo_overdensity"), 500)
  f <- tempfile(fileext = ".yml")
  writeLines(YAML, f)
  g <- settings_from_file(f)
  expect_equal(settings_get(g, "parameters.h0"), 70)
  expect_equal(settings_describe(g)[["parameters.h0"]]$source, paste0("file:", f))
  settings_set_named(s, "parameters", "planck2018_ttteee_lowe_lensing_bao")
  expect_equal(settings_get(s, "parameters"), "planck2018_ttteee_lowe_lensing_bao")
  expect_error(settings_set(s, "no_such_key", 1), class = "ricemath_config_error")
})

test_that("the order of the sources: file, variables, program, argument", {
  f <- tempfile(fileext = ".yml")
  writeLines(c("cosmo:", "  w0: -0.9", "  wa: 0.1"), f)
  w <- function(s) c(settings_get(s, "w0"), settings_get(s, "wa"), settings_get(s, "halo_overdensity"))
  expect_equal(w(settings_from_env(list())), c(-1, 0, 200))
  expect_equal(w(settings_from_env(list(RICEMATH_CONFIG = f))), c(-0.9, 0.1, 200))
  both <- settings_from_env(list(RICEMATH_CONFIG = f, RICEMATH_COSMO_W0 = "-0.8"))
  expect_equal(w(both), c(-0.8, 0.1, 200))
  settings_set(both, "w0", -0.7)
  expect_equal(settings_get(both, "w0"), -0.7)
  expect_error(suppressWarnings(settings_from_env(list(RICEMATH_CONFIG = tempfile(fileext = ".yml")))))
  s <- settings_default()
  settings_set(s, "w0", -0.6)
  expect_false(comoving_distance(1, settings = s) == comoving_distance(1, settings = settings_default()))
})

test_that("settings= gives the result of the model call; no argument keeps the bits", {
  s <- settings_default()
  settings_set(s, "parameters.h0", 70)
  settings_set(s, "parameters.om0", 0.3)
  settings_set(s, "include_radiation", 0)
  m <- cosmology_flat(70, 0.3)
  expect_equal(comoving_distance(1, settings = s), comoving_distance(m, 1), tolerance = 1e-9)
  expect_error(comoving_distance(-1, settings = s), class = "invalid_input")
  expect_identical(age(m, 1), cosmo_call("age", m$params, 1)$values)
})

# Given generated halo inputs, when settings become an R model, then its checked
# values and halo results agree with the existing replay route.
test_that("settings_cosmology replays the models of tests/data/halo.tsv", {
  candidates <- file.path(c("../../../tests/data", "../../tests/data", "tests/data"), "halo.tsv")
  p <- candidates[file.exists(candidates)][1L]
  skip_if(is.na(p), "halo.tsv not found")
  d <- read.delim(p, comment.char = "#", stringsAsFactors = FALSE)
  d <- d[d$type == "f64" & d$function. %in% c("halo_radius_kpc", "halo_mass_msun"), ]
  expect_gt(nrow(d), 0L)
  for (i in seq_len(nrow(d))) {
    r <- d[i, ]
    s <- settings_default()
    settings_set(s, "parameters.h0", as.numeric(r$a1))
    settings_set(s, "parameters.om0", as.numeric(r$a2))
    settings_set(s, "include_radiation", 0)
    settings_set(s, "halo_overdensity", as.numeric(r$a5))
    settings_set_named(s, "halo_reference", "critical")
    m <- settings_cosmology(s)
    expect_s3_class(m, "ricemath_cosmology")
    expect_identical(model_values(m), model_values(cosmology_flat(as.numeric(r$a1), as.numeric(r$a2))))
    args <- list(as.numeric(r$a3), as.numeric(r$a4), settings = s)
    got <- do.call(get(r$function.), args)
    oracle <- as.numeric(r$value)
    expect_lte(abs(got - oracle), as.numeric(r$k) * 2^-52 * abs(oracle))
  }
})

test_that("settings_cosmology preserves radiation and dark energy choices", {
  for (de in c("lambda", "constant_w", "w0wa")) {
    s <- settings_default()
    w0 <- if (de == "lambda") -1 else -0.9
    wa <- if (de == "w0wa") 0.1 else 0
    settings_set(s, "w0", w0)
    settings_set(s, "wa", wa)
    for (rad in c(0, 1)) {
      settings_set(s, "include_radiation", rad)
      m <- settings_cosmology(s)
      reference <- set_params(settings_get(s, "parameters"), use_radiation = rad == 1)
      reference$params[2] <- match(de, c("lambda", "constant_w", "w0wa")) - 1
      reference$params[8:9] <- c(w0, wa)
      expect_identical(m$params[-5L], reference$params[-5L])
      expect_identical(model_values(m), model_values(reference))
      expect_identical(age(m, 1), age(1, settings = s))
    }
  }
  s <- settings_default()
  settings_set(s, "parameters.om0", 1)
  expect_error(settings_cosmology(s), class = "ricemath_cosmo_error")
  expect_error(settings_cosmology(list()), class = "ricemath_type_error")
})
