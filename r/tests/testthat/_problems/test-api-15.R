# Extracted from test-api.R:15

# setup ------------------------------------------------------------------------
library(testthat)
test_env <- simulate_test_env(package = "ricemathcosmo", path = "..")
attach(test_env, warn.conflicts = FALSE)

# test -------------------------------------------------------------------------
m <- cosmology_flat(67.5, 0.31, t_cmb0 = 2.725, n_eff = 3.046)
