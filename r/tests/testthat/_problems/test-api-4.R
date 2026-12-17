# Extracted from test-api.R:4

# setup ------------------------------------------------------------------------
library(testthat)
test_env <- simulate_test_env(package = "ricemathcosmo", path = "..")
attach(test_env, warn.conflicts = FALSE)

# test -------------------------------------------------------------------------
m <- cosmology_flat(67.5, 0.31)
