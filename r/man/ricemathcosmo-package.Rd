\name{ricemathcosmo-package}
\alias{ricemathcosmo-package}
\alias{ricemathcosmo}
\alias{settings_cosmology}
\alias{cosmology_flat}
\alias{cosmology_curved}
\alias{model_values}
\alias{cosmo_call}
\alias{cosmo_version}
\title{Distances, ages, volumes and growth in an expanding universe}
\description{
Make a model of the universe with \code{cosmology_flat} or \code{cosmology_curved}.
Then call a function such as \code{luminosity_distance(model, z)} or \code{age(model, z)}.
Distances are in Mpc, times in Gyr, densities in kg/m^3 and volumes in Mpc^3.
Each function takes \code{single = TRUE} to use the single precision functions of the C library.
A value that the C library rejects gives an error of class \code{ricemath_cosmo_error}.
}
\usage{
cosmology_flat(h0, om0, dark_energy = "lambda", w0 = -1, wa = 0, t_cmb0 = 0, n_eff = 0)
cosmology_curved(h0, om0, ode0, dark_energy = "lambda", w0 = -1, wa = 0, t_cmb0 = 0, n_eff = 0)
model_values(cosmo, single = FALSE)
cosmo_call(name, params, args = numeric(0), single = FALSE)
cosmo_version()
settings_cosmology(s)
}
\arguments{
\item{s}{A settings object made with \code{settings_default}.}
\item{h0}{The Hubble constant in km/s/Mpc.}
\item{om0}{The matter share of the density today.}
\item{ode0}{The dark energy share (curved models).}
\item{dark_energy}{One of \code{"lambda"}, \code{"constant_w"} or \code{"w0wa"}.}
\item{w0, wa}{Dark energy parameters.}
\item{t_cmb0}{The background temperature in K.}
\item{n_eff}{The number of neutrino kinds.}
\item{cosmo}{A model made with \code{cosmology_flat} or \code{cosmology_curved}.}
\item{single}{Use single precision.}
\item{name, params, args}{Low level call: function name, nine model numbers, and the numeric arguments.}
}
\value{
A model, a list of model values, a number, or (for \code{cosmo_call}) a list with the status code, the values and the field name.
}
\examples{
\dontrun{
m <- cosmology_flat(67.5, 0.31, t_cmb0 = 2.725, n_eff = 3.046)
luminosity_distance(m, 1)
}
}
