# Given the mpmath reference files of tests/data, when each power spectrum, transfer and
# redshift function is called, then it agrees at the tolerance of the Rust test.
# Given a bad input, then the caller gets an R error of class invalid_input.
.data_file <- function(name) {
  for (d in c("../../../tests/data", "../../tests/data", "tests/data")) {
    p <- file.path(d, name)
    if (file.exists(p)) return(p)
  }
  NULL
}
.rows <- function(name) {
  p <- .data_file(name)
  skip_if(is.null(p), "reference file not found")
  read.delim(p, comment.char = "#", stringsAsFactors = FALSE)
}

test_that("power spectrum, sigma8 and amplitude agree with the reference file", {
  d <- .rows("power_spectrum.tsv")
  expect_equal(nrow(d), 16L)
  for (i in seq_len(nrow(d))) {
    r <- d[i, ]
    m <- cosmology_flat(r$h * 100, r$omega_m)
    got <- switch(r$function.,
      power = power_spectrum_eh98(m, r$arg1, r$arg2, r$ns, 2.5e4, r$omega_b, r$t_cmb),
      sigma8 = sigma8_from_amplitude(m, r$ns, r$arg1, r$omega_b, r$t_cmb),
      amplitude = amplitude_from_sigma8(m, r$ns, r$arg1, r$omega_b, r$t_cmb))
    expect_lte(abs(got - r$o), r$rel * abs(r$o))
  }
})

test_that("transfer functions agree with the reference file", {
  d <- .rows("transfer_eh98.tsv")
  for (i in seq_len(nrow(d))) {
    r <- d[i, ]
    f <- if (r$function. == "transfer_eh98") transfer_eh98 else transfer_eh98_nowiggle
    got <- f(r$k, r$omega_m, r$omega_b, r$h, r$t_cmb)
    expect_lte(abs(got - r$o), r$rel * (abs(r$o) + 1e-3))
  }
})

test_that("recombination and drag redshifts agree with the reference file", {
  d <- .rows("recombination.tsv")
  d <- d[d$type == "f64", ]
  expect_gt(nrow(d), 0L)
  for (i in seq_len(nrow(d))) {
    r <- d[i, ]
    f <- get(r$function.)
    got <- f(r$baryon_h2, r$matter_h2)
    expect_lte(abs(got - r$o), r$k * 2^-52 * abs(r$o))
  }
})

test_that("bad input gives an invalid_input error", {
  m <- cosmology_flat(70, 0.3)
  expect_error(transfer_eh98(-1, 0.3, 0.05, 0.7, 2.725), class = "invalid_input")
  expect_error(transfer_eh98_nowiggle(-1, 0.3, 0.05, 0.7, 2.725), class = "invalid_input")
  expect_error(recombination_redshift_hs96(-0.1, 0.1), class = "invalid_input")
  expect_error(drag_redshift_eh98(-0.1, 0.1), class = "invalid_input")
  expect_error(power_spectrum_eh98(m, -1, 0, 0.96, 2.5e4, 0.05, 2.725), class = "invalid_input")
  expect_error(sigma8_from_amplitude(m, 0.96, -1, 0.05, 2.725), class = "invalid_input")
  expect_error(amplitude_from_sigma8(m, 0.96, -1, 0.05, 2.725), class = "invalid_input")
})
