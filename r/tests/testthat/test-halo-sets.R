# Given tests/data/halo.tsv and the named parameter sets, when each new R function is called,
# then it agrees with the reference file at the tolerance of the Rust test, and one invalid
# input per function gives an R error of class invalid_input.
.halo_file <- function() {
  for (d in c("../../../tests/data", "../../tests/data", "tests/data")) {
    p <- file.path(d, "halo.tsv")
    if (file.exists(p)) return(p)
  }
  NULL
}

test_that("halo functions agree with tests/data/halo.tsv in f64 and f32", {
  p <- .halo_file()
  skip_if(is.null(p), "halo.tsv not found")
  d <- read.delim(p, comment.char = "#", stringsAsFactors = FALSE)
  count <- 0L
  for (i in seq_len(nrow(d))) {
    r <- d[i, ]
    if (r$function. == "tinker_alpha") next
    single <- r$type == "f32"
    eps <- if (single) 2^-23 else 2^-52
    a1 <- suppressWarnings(as.numeric(r$a1))
    a2 <- suppressWarnings(as.numeric(r$a2))
    a3 <- suppressWarnings(as.numeric(r$a3))
    a4 <- suppressWarnings(as.numeric(r$a4))
    a5 <- suppressWarnings(as.numeric(r$a5))
    got <- switch(r$function.,
      virial_overdensity_bn98 = virial_overdensity_bn98(cosmology_flat(a1, a2), a3, single = single),
      halo_radius_kpc = halo_radius_kpc(cosmology_flat(a1, a2), a3, a4, a5, single = single),
      halo_mass_msun = halo_mass_msun(cosmology_flat(a1, a2), a3, a4, a5, single = single),
      nfw_density_msun_kpc3 = nfw_density_msun_kpc3(a1, a2, a3, a4, single = single),
      nfw_enclosed_mass_msun = nfw_enclosed_mass_msun(a1, a2, a3, a4, single = single),
      nfw_circular_velocity_km_s = nfw_circular_velocity_km_s(a1, a2, a3, a4, single = single),
      nfw_potential_km2_s2 = nfw_potential_km2_s2(a1, a2, a3, a4, single = single),
      nfw_convert_concentration = nfw_convert_concentration(a1, a2, a3, single = single),
      halo_concentration = halo_concentration(r$key, a1, a2, single = single),
      halo_multiplicity = halo_multiplicity(r$key, a1, a2, single = single),
      stop("unexpected function: ", r$function.)
    )
    oracle <- as.numeric(r$value)
    bound <- as.numeric(r$k) * eps * abs(oracle)
    expect_lte(abs(got - oracle), bound)
    count <- count + 1L
  }
  expect_gte(count, 200L)
})

test_that("named parameter sets and observer conveniences work", {
  n <- set_count()
  expect_gte(n, 4L)
  keys <- vapply(seq_len(n) - 1L, set_key, character(1))
  expect_true("planck2018_ttteee_lowe_lensing" %in% keys)
  expect_true("wmap9_ecmb_bao_h0" %in% keys)

  vals <- set_values_of("planck2018_ttteee_lowe_lensing")
  expect_length(vals, 25L)
  expect_equal(vals[1], 67.36, tolerance = 1e-12)
  expect_true(is.finite(vals[22]))

  m_no_rad <- set_params("planck2018_ttteee_lowe_lensing", use_radiation = FALSE)
  m_rad <- set_params("planck2018_ttteee_lowe_lensing", use_radiation = TRUE)
  expect_equal(model_values(m_no_rad)$or0, 0)
  expect_gt(model_values(m_rad)$or0, 0)

  m <- cosmology_flat(67.4, 0.315)
  expect_equal(proper_kpc_per_arcsec(m, 1) * 60, proper_kpc_per_arcmin(m, 1), tolerance = 1e-12)
  expect_equal(proper_kpc_per_arcsec(m, 1, single = TRUE), proper_kpc_per_arcsec(m, 1), tolerance = 1e-5)
  expect_equal(lookback_time_between(m, 0.5, 0.5), 0)
  expect_equal(lookback_time_between(m, 0.5, 2.0), lookback_time(m, 2.0) - lookback_time(m, 0.5), tolerance = 1e-12)
  expect_equal(lookback_time_between(m, 0.5, 2.0, single = TRUE), lookback_time_between(m, 0.5, 2.0), tolerance = 1e-5)
  whole_sky_deg2 <- 129600 / pi
  expect_equal(survey_comoving_volume(m, 0.5, 1.5, 1000), comoving_volume_between(m, 0.5, 1.5) * (1000 / whole_sky_deg2), tolerance = 1e-12)
  expect_equal(survey_comoving_volume(m, 0.5, 1.5, 100, single = TRUE), survey_comoving_volume(m, 0.5, 1.5, 100), tolerance = 1e-5)

  flux <- 1e-12
  lum <- luminosity_erg_s(m, 1.0, flux)
  expect_equal(flux_erg_s_cm2(m, 1.0, lum), flux, tolerance = 1e-12)
  expect_equal(band_luminosity_erg_s(m, 1.0, flux, 2.0), lum, tolerance = 1e-12)
})

test_that("one invalid input per new function gives invalid_input", {
  m <- cosmology_flat(70, 0.3)
  expect_error(proper_kpc_per_arcsec(m, -1), class = "invalid_input")
  expect_error(lookback_time_between(m, -1, 1), class = "invalid_input")
  expect_error(survey_comoving_volume(m, 0.5, 1.5, -1), class = "invalid_input")
  expect_error(luminosity_erg_s(m, -1, 1e-12), class = "invalid_input")
  expect_error(flux_erg_s_cm2(m, -1, 1e42), class = "invalid_input")
  expect_error(band_luminosity_erg_s(m, -1, 1e-12, 2.0), class = "invalid_input")
  expect_error(virial_overdensity_bn98(m, -1), class = "invalid_input")
  expect_error(halo_radius_kpc(m, 0, -1, 200), class = "invalid_input")
  expect_error(halo_mass_msun(m, 0, -1, 200), class = "invalid_input")
  expect_error(nfw_density_msun_kpc3(-1, 200, 10, 10), class = "invalid_input")
  expect_error(nfw_enclosed_mass_msun(-1, 200, 10, 10), class = "invalid_input")
  expect_error(nfw_circular_velocity_km_s(-1, 200, 10, 10), class = "invalid_input")
  expect_error(nfw_potential_km2_s2(-1, 200, 10, 10), class = "invalid_input")
  expect_error(nfw_convert_concentration(-1, 200, 500), class = "invalid_input")
  expect_error(halo_concentration("no_such_relation", 1e12, 0), class = "invalid_input")
  expect_error(halo_multiplicity("no_such_set", 1.0, 0), class = "invalid_input")
  expect_error(set_key(999L), class = "invalid_input")
  expect_error(set_values_of("no_such_set"), class = "invalid_input")
  expect_error(set_params("no_such_set"), class = "invalid_input")
})
