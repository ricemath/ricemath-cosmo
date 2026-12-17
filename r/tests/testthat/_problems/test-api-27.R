# Extracted from test-api.R:27

# setup ------------------------------------------------------------------------
library(testthat)
test_env <- simulate_test_env(package = "ricemathcosmo", path = "..")
attach(test_env, warn.conflicts = FALSE)

# test -------------------------------------------------------------------------
m <- cosmology_curved(70, 0.3, 0.6)
