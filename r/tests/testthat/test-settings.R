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
