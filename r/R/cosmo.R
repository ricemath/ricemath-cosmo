# R layer of ricemathcosmo. Every calculation is done by the C library through .Call.

.de_codes <- c(lambda = 0, constant_w = 1, w0wa = 2)

.make_cosmology <- function(kind, h0, om0, ode0, dark_energy, w0, wa, t_cmb0, n_eff) {
  de <- match.arg(dark_energy, names(.de_codes))
  p <- as.numeric(c(kind, .de_codes[[de]], h0, om0, ode0, t_cmb0, n_eff, w0, wa))
  stopifnot(length(p) == 9L)
  structure(list(params = p), class = "ricemath_cosmology")
}

#' Make a model of a flat universe.
#' @export
cosmology_flat <- function(h0, om0, dark_energy = "lambda", w0 = -1, wa = 0,
                           t_cmb0 = 0, n_eff = 0) {
  cosmo <- .make_cosmology(0, h0, om0, 0, dark_energy, w0, wa, t_cmb0, n_eff)
  .check_model(cosmo)
  cosmo
}

#' Make a model of a curved universe.
#' @export
cosmology_curved <- function(h0, om0, ode0, dark_energy = "lambda", w0 = -1, wa = 0,
                             t_cmb0 = 0, n_eff = 0) {
  cosmo <- .make_cosmology(1, h0, om0, ode0, dark_energy, w0, wa, t_cmb0, n_eff)
  .check_model(cosmo)
  cosmo
}

.signal <- function(fn, res) {
  kind <- bitwAnd(res$code, 255L)
  name <- .Call(C_rm_kind_name, kind)
  field <- if (kind == 1L && nzchar(res$field)) res$field else NA_character_
  msg <- if (is.na(field)) {
    sprintf("%s: %s", fn, name)
  } else {
    sprintf("%s: %s: %s", fn, name, field)
  }
  stop(structure(
    class = c("ricemath_cosmo_error", name, "error", "condition"),
    list(message = msg, call = NULL, code = res$code, kind = kind, kind_name = name, field = field)
  ))
}

.check_model <- function(cosmo) {
  res <- .Call(C_rm_model, cosmo$params, FALSE)
  if (res$code != 0L) .signal("cosmology", res)
  invisible(cosmo)
}

#' Read the checked values of a model.
#' @export
model_values <- function(cosmo, single = FALSE) {
  res <- .Call(C_rm_model, .params(cosmo), isTRUE(single))
  if (res$code != 0L) .signal("model_values", res)
  setNames(as.list(res$values), c("h0", "om0", "ode0", "ogamma0", "onu0", "or0", "ok0", "flat"))
}

.params <- function(cosmo) {
  if (!inherits(cosmo, "ricemath_cosmology")) {
    stop("cosmo must be made with cosmology_flat or cosmology_curved", call. = FALSE)
  }
  cosmo$params
}

#' Call one C function without raising an error. Returns list(code, values, field).
#' @export
cosmo_call <- function(name, params, args = numeric(0), single = FALSE) {
  .Call(C_rm_call, name, as.numeric(params), as.numeric(args), isTRUE(single))
}

#' The version string of the C library.
#' @export
cosmo_version <- function() .Call(C_rm_version)

.call_vec <- function(fn, cosmo, ..., single = FALSE) {
  p <- .params(cosmo)
  args <- list(...)
  if (.any_measured(args)) {
    return(.propagate(fn, p, args, .arg_labels(substitute(list(...))), single, TRUE))
  }
  n <- if (length(args)) max(lengths(args)) else 1L
  if (length(args) && any(lengths(args) == 0L)) return(numeric(0))
  out <- numeric(n)
  for (i in seq_len(n)) {
    a <- vapply(args, function(v) as.numeric(v[[(i - 1L) %% length(v) + 1L]]), numeric(1))
    res <- cosmo_call(fn, p, a, single)
    if (res$code != 0L) .signal(fn, res)
    out[i] <- res$values
  }
  out
}

.one <- function(fn) {
  force(fn)
  function(cosmo, z, single = FALSE) .call_vec(fn, cosmo, z, single = single)
}
.none <- function(fn) {
  force(fn)
  function(cosmo, single = FALSE) .call_vec(fn, cosmo, single = single)
}
.two <- function(fn) {
  force(fn)
  function(cosmo, z1, z2, single = FALSE) .call_vec(fn, cosmo, z1, z2, single = single)
}

#' @export
e_function <- .one("e_function")
#' @export
inv_e_function <- .one("inv_e_function")
#' @export
hubble_parameter <- .one("hubble_parameter")
#' @export
omega_matter <- .one("omega_matter")
#' @export
omega_dark_energy <- .one("omega_dark_energy")
#' @export
omega_photon <- .one("omega_photon")
#' @export
omega_neutrino <- .one("omega_neutrino")
#' @export
omega_curvature <- .one("omega_curvature")
#' @export
critical_density <- .one("critical_density")
#' @export
dark_energy_density_scale <- .one("dark_energy_density_scale")
#' @export
dark_energy_w <- .one("dark_energy_w")
#' @export
hubble_distance <- .none("hubble_distance")
#' @export
hubble_time <- .none("hubble_time")
#' @export
comoving_distance <- .one("comoving_distance")
#' @export
transverse_comoving_distance <- .one("transverse_comoving_distance")
#' @export
luminosity_distance <- .one("luminosity_distance")
#' @export
angular_diameter_distance <- .one("angular_diameter_distance")
#' @export
comoving_distance_between <- .two("comoving_distance_between")
#' @export
angular_diameter_distance_between <- .two("angular_diameter_distance_between")
#' @export
distance_modulus <- .one("distance_modulus")
#' @export
proper_kpc_per_arcmin <- .one("proper_kpc_per_arcmin")
#' @export
comoving_kpc_per_arcmin <- .one("comoving_kpc_per_arcmin")
#' @export
comoving_volume <- .one("comoving_volume")
#' @export
differential_comoving_volume <- .one("differential_comoving_volume")
#' @export
lookback_time <- .one("lookback_time")
#' @export
age <- .one("age")
#' @export
redshift_at_comoving_distance <- .one("redshift_at_comoving_distance")
#' @export
redshift_at_luminosity_distance <- .one("redshift_at_luminosity_distance")
#' @export
redshift_at_distance_modulus <- .one("redshift_at_distance_modulus")
#' @export
redshift_at_lookback_time <- .one("redshift_at_lookback_time")
#' @export
redshift_at_age <- .one("redshift_at_age")
#' @export
growth_factor <- .one("growth_factor")
#' @export
growth_rate <- .one("growth_rate")
#' @export
particle_horizon <- .one("particle_horizon")
#' @export
sound_horizon <- function(cosmo, ob0, z, single = FALSE) .call_vec("sound_horizon", cosmo, ob0, z, single = single)
#' @export
comoving_volume_between <- .two("comoving_volume_between")

.call_vec_np <- function(fn, ..., single = FALSE) {
  args <- list(...)
  if (.any_measured(args)) {
    return(.propagate(fn, numeric(9), args, .arg_labels(substitute(list(...))), single, FALSE))
  }
  if (any(lengths(args) == 0L)) return(numeric(0))
  n <- max(lengths(args))
  out <- numeric(n)
  for (i in seq_len(n)) {
    a <- vapply(args, function(v) as.numeric(v[[(i - 1L) %% length(v) + 1L]]), numeric(1))
    res <- .Call(C_rm_call_np, fn, a, isTRUE(single))
    if (res$code != 0L) .signal(fn, res)
    out[i] <- res$values
  }
  out
}

#' @export
power_spectrum_eh98 <- function(cosmo, k, z, n_s, amplitude, omega_b, t_cmb, single = FALSE) {
  .call_vec("power_spectrum_eh98", cosmo, k, z, n_s, amplitude, omega_b, t_cmb, single = single)
}
#' @export
sigma8_from_amplitude <- function(cosmo, n_s, amplitude, omega_b, t_cmb, single = FALSE) {
  .call_vec("sigma8_from_amplitude", cosmo, n_s, amplitude, omega_b, t_cmb, single = single)
}
#' @export
amplitude_from_sigma8 <- function(cosmo, n_s, sigma8, omega_b, t_cmb, single = FALSE) {
  .call_vec("amplitude_from_sigma8", cosmo, n_s, sigma8, omega_b, t_cmb, single = single)
}
#' @export
transfer_eh98 <- function(k, omega_m, omega_b, h, t_cmb, single = FALSE) {
  .call_vec_np("transfer_eh98", k, omega_m, omega_b, h, t_cmb, single = single)
}
#' @export
transfer_eh98_nowiggle <- function(k, omega_m, omega_b, h, t_cmb, single = FALSE) {
  .call_vec_np("transfer_eh98_nowiggle", k, omega_m, omega_b, h, t_cmb, single = single)
}
#' @export
recombination_redshift_hs96 <- function(baryon_h2, matter_h2, single = FALSE) {
  .call_vec_np("recombination_redshift_hs96", baryon_h2, matter_h2, single = single)
}
#' @export
drag_redshift_eh98 <- function(baryon_h2, matter_h2, single = FALSE) {
  .call_vec_np("drag_redshift_eh98", baryon_h2, matter_h2, single = single)
}

# ---- Uncertain numbers -------------------------------------------------------------------------
# An argument is uncertain when it is an S3 object whose accessors nominal() and std_dev() give
# numbers (the class "uncertain" reads the elements of that name). The plain path above never
# reaches this code. The C _propagate function gives the plain value and the gradient; the result
# is value + sum(g[i] * (x[i] - nominal(x[i]))), built with the operators of the caller's class.

#' Nominal value of an uncertain object (NULL when the object has none).
#' @export
nominal <- function(x) UseMethod("nominal")
#' @export
nominal.default <- function(x) if (is.list(x) && !is.null(names(x))) x[["nominal"]] else NULL

#' Standard deviation of an uncertain object (NULL when the object has none).
#' @export
std_dev <- function(x) UseMethod("std_dev")
#' @export
std_dev.default <- function(x) if (is.list(x) && !is.null(names(x))) x[["std_dev"]] else NULL

#' Covariance of two uncertain objects, or NULL when the class gives none.
#' @export
covariance <- function(x, y) UseMethod("covariance")
#' @export
covariance.default <- function(x, y) NULL

.measured <- function(x) is.object(x) && !is.null(nominal(x)) && !is.null(std_dev(x))

.any_measured <- function(args) {
  for (a in args) {
    if (is.object(a) && .measured(a)) return(TRUE)
    if (is.list(a) && !is.object(a) && any(vapply(a, .measured, logical(1)))) return(TRUE)
  }
  FALSE
}

.arg_labels <- function(call) {
  out <- as.character(call)[-1L]
  vapply(out, function(s) if (grepl("^[A-Za-z_.][A-Za-z0-9_.]*$", s)) s else "argument", "")
}

.type_error <- function(msg) {
  stop(structure(class = c("ricemath_type_error", "error", "condition"),
                 list(message = msg, call = NULL)))
}

.num <- function(x, what) {
  if (!is.numeric(x) || length(x) != 1L) .type_error(sprintf("%s must be one real number", what))
  as.numeric(x)
}

.signal_u <- function(fn, res, labels) {
  kind <- bitwAnd(res$code, 255L)
  name <- .Call(C_rm_kind_name, kind)
  place <- bitwShiftR(res$code, 8L)
  field <- if (nzchar(res$field)) res$field else if (place >= 1L && place <= length(labels)) labels[[place]] else NA_character_
  msg <- if (is.na(field)) sprintf("%s: %s", fn, name) else sprintf("%s: %s: %s", fn, name, field)
  if (nzchar(res$reason)) msg <- sprintf("%s (%s)", msg, res$reason)
  stop(structure(
    class = c("ricemath_cosmo_error", name, "error", "condition"),
    list(message = msg, call = NULL, code = res$code, kind = kind, kind_name = name, field = field)
  ))
}

.correlation <- function(objs, sds) {
  n <- length(objs)
  m <- diag(1, n)
  dependent <- FALSE
  for (i in seq_len(n)) for (j in seq_len(n)) {
    if (i == j || is.null(objs[[i]]) || is.null(objs[[j]])) next
    if (identical(objs[[i]], objs[[j]])) {
      m[i, j] <- 1
      dependent <- TRUE
    } else if (sds[[i]] > 0 && sds[[j]] > 0) {
      cv <- covariance(objs[[i]], objs[[j]])
      if (!is.null(cv)) {
        m[i, j] <- .num(cv, "covariance") / (sds[[i]] * sds[[j]])
        dependent <- dependent || m[i, j] != 0
      }
    }
  }
  if (dependent) m else NULL
}

.cprop <- function(...) .Call(C_rm_propagate, ...)

.propagate <- function(fn, p, args, labels, single, takes_model) {
  for (a in args) {
    if (is.list(a) && !is.object(a) && any(vapply(a, .measured, logical(1)))) {
      .type_error("uncertain numbers are not supported in array arguments; pass plain numbers")
    }
  }
  is_m <- vapply(args, .measured, logical(1))
  if (any(!is_m & lengths(args) != 1L)) {
    .type_error("an uncertain argument needs scalar arguments; arrays are not supported")
  }
  noms <- numeric(length(args))
  sds <- numeric(length(args))
  objs <- vector("list", length(args))
  for (i in seq_along(args)) {
    if (is_m[[i]]) {
      noms[[i]] <- .num(nominal(args[[i]]), paste0(labels[[i]], " nominal"))
      sds[[i]] <- .num(std_dev(args[[i]]), "std_dev")
      objs[[i]] <- args[[i]]
    } else {
      noms[[i]] <- .num(args[[i]], labels[[i]])
    }
  }
  head <- if (takes_model) p[3:9] else numeric(0)
  all_labels <- c(if (takes_model) c("h0", "om0", "ode0", "t_cmb0", "n_eff", "w0", "wa"), labels)
  values <- c(head, noms)
  sigmas <- c(numeric(length(head)), sds)
  corr <- .correlation(c(vector("list", length(head)), objs), sigmas)
  res <- .cprop(fn, as.numeric(p), values, sigmas, if (is.null(corr)) NULL else as.numeric(t(corr)), isTRUE(single))
  if (res$code != 0L) .signal_u(fn, res, all_labels)
  kind <- bitwAnd(res$note, 255L)
  place <- bitwShiftR(res$note, 8L)
  where <- if (place >= 1L && place <= length(all_labels)) all_labels[[place]] else "result"
  if (kind == 2L || !is.finite(res$value)) {
    stop(structure(
      class = c("ricemath_cosmo_error", "unavailable", "error", "condition"),
      list(message = sprintf("%s: unavailable: %s", fn, where), call = NULL, code = 9L, kind = 9L,
           kind_name = "unavailable", field = where)
    ))
  }
  if (kind == 1L) {
    warning(structure(
      class = c("near_limit", "ricemath_cosmo_warning", "warning", "condition"),
      list(message = sprintf("%s: %s is near a limit of the method", fn, where), call = NULL, input = where)
    ))
  }
  result <- res$value
  off <- length(head)
  for (i in seq_along(args)) {
    if (is_m[[i]]) result <- result + res$grad[[off + i]] * (objs[[i]] - noms[[i]])
  }
  result
}

#' @export
proper_kpc_per_arcsec <- .one("proper_kpc_per_arcsec")
#' @export
lookback_time_between <- .two("lookback_time_between")
#' @export
survey_comoving_volume <- function(cosmo, z1, z2, area_deg2, single = FALSE) .call_vec("survey_comoving_volume", cosmo, z1, z2, area_deg2, single = single)
#' @export
virial_overdensity_bn98 <- .one("virial_overdensity_bn98")
#' @export
halo_radius_kpc <- function(cosmo, z, mass_msun, overdensity, single = FALSE) .call_vec("halo_radius_kpc", cosmo, z, mass_msun, overdensity, single = single)
#' @export
halo_mass_msun <- function(cosmo, z, radius_kpc, overdensity, single = FALSE) .call_vec("halo_mass_msun", cosmo, z, radius_kpc, overdensity, single = single)
#' @export
luminosity_erg_s <- function(cosmo, z, flux_erg_s_cm2) .call_vec("luminosity_erg_s", cosmo, z, flux_erg_s_cm2)
#' @export
flux_erg_s_cm2 <- function(cosmo, z, luminosity_erg_s) .call_vec("flux_erg_s_cm2", cosmo, z, luminosity_erg_s)
#' @export
band_luminosity_erg_s <- function(cosmo, z, flux_erg_s_cm2, photon_index) .call_vec("band_luminosity_erg_s", cosmo, z, flux_erg_s_cm2, photon_index)
#' @export
nfw_density_msun_kpc3 <- function(mass_msun, radius_kpc, concentration, r_kpc, single = FALSE) .call_vec_np("nfw_density_msun_kpc3", mass_msun, radius_kpc, concentration, r_kpc, single = single)
#' @export
nfw_enclosed_mass_msun <- function(mass_msun, radius_kpc, concentration, r_kpc, single = FALSE) .call_vec_np("nfw_enclosed_mass_msun", mass_msun, radius_kpc, concentration, r_kpc, single = single)
#' @export
nfw_circular_velocity_km_s <- function(mass_msun, radius_kpc, concentration, r_kpc, single = FALSE) .call_vec_np("nfw_circular_velocity_km_s", mass_msun, radius_kpc, concentration, r_kpc, single = single)
#' @export
nfw_potential_km2_s2 <- function(mass_msun, radius_kpc, concentration, r_kpc, single = FALSE) .call_vec_np("nfw_potential_km2_s2", mass_msun, radius_kpc, concentration, r_kpc, single = single)
#' @export
nfw_convert_concentration <- function(concentration, overdensity_from, overdensity_to, single = FALSE) .call_vec_np("nfw_convert_concentration", concentration, overdensity_from, overdensity_to, single = single)

.call_key <- function(fn, key, a, b, single = FALSE) {
  if (!is.character(key) || length(key) != 1L) stop("key must be one string", call. = FALSE)
  n <- max(length(a), length(b))
  if (length(a) == 0L || length(b) == 0L) return(numeric(0))
  out <- numeric(n)
  for (i in seq_len(n)) {
    res <- .Call(C_rm_call_key, fn, key, c(as.numeric(a[[(i - 1L) %% length(a) + 1L]]), as.numeric(b[[(i - 1L) %% length(b) + 1L]])), isTRUE(single))
    if (res$code != 0L) .signal(fn, res)
    out[i] <- res$values
  }
  out
}

#' @export
halo_concentration <- function(key, mass_msun_per_h, z, single = FALSE) .call_key("halo_concentration", key, mass_msun_per_h, z, single)
#' @export
halo_multiplicity <- function(key, sigma, z, single = FALSE) .call_key("halo_multiplicity", key, sigma, z, single)

#' The number of named parameter sets.
#' @export
set_count <- function() .Call(C_rm_set_count)

#' The key of a named parameter set; index counts from 0.
#' @export
set_key <- function(index) {
  res <- .Call(C_rm_set_key, as.integer(index))
  if (res$code != 0L) .signal("set_key", res)
  res$field
}

#' The values of a named parameter set: value, upper and lower error of h0, om0, ode0,
#' ob_h2, oc_h2, n_s and sigma8, then t_cmb0, n_eff, sum_m_nu_ev and ob0 (NaN when not given).
#' @export
set_values_of <- function(key) {
  res <- .Call(C_rm_set_values, key)
  if (res$code != 0L) .signal("set_values_of", res)
  res$values
}

#' The flat model of a named parameter set.
#' @export
set_params <- function(key, use_radiation = FALSE) {
  res <- .Call(C_rm_set_params, key, isTRUE(use_radiation))
  if (res$code != 0L) .signal("set_params", res)
  structure(list(params = res$values), class = "ricemath_cosmology")
}
