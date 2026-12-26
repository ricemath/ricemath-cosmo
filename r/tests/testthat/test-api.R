# Given an input the C library rejects, when a function is called,
# then the caller gets an R error of class ricemath_cosmo_error and the session goes on.
test_that("a bad redshift is a catchable error with the field name", {
  m <- cosmology_flat(67.5, 0.31)
  e <- tryCatch(age(m, -1), error = function(e) e)
  expect_s3_class(e, "ricemath_cosmo_error")
  expect_s3_class(e, "invalid_input")
  expect_equal(e$field, "z")
  expect_error(cosmology_flat(-1, 0.3), class = "invalid_input")
  expect_error(age("not a model", 1), "cosmo must be made")
})

# Given a model and the C result, when the wrappers are called, then they agree.
test_that("wrappers agree with the raw C call and are vectorised", {
  m <- cosmology_flat(67.5, 0.31, t_cmb0 = 2.725, n_eff = 3.046)
  raw <- cosmo_call("luminosity_distance", m$params, 1)
  expect_equal(raw$code, 0L)
  expect_identical(luminosity_distance(m, 1), raw$values)
  expect_length(age(m, c(0, 1, 2)), 3L)
  expect_equal(hubble_time(m), cosmo_call("hubble_time", m$params)$values)
  expect_equal(redshift_at_age(m, age(m, 1)), 1, tolerance = 1e-6)
  expect_equal(model_values(m)$ok0, 0, tolerance = 1e-12)
  expect_true(nzchar(cosmo_version()))
})

test_that("single precision and curved models work", {
  m <- cosmology_curved(70, 0.3, 0.6)
  expect_equal(comoving_distance(m, 1, single = TRUE), comoving_distance(m, 1), tolerance = 1e-5)
  expect_error(cosmo_call("no_such_function", m$params, 1), "unknown function")
})
